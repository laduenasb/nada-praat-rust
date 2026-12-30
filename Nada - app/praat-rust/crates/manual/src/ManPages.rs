// SPDX-License-Identifier: GPL-3.0-or-later
//! sys/ManPages.cpp y sys/ManPages.h. Copyright (C) 1996-2026 Paul Boersma.
use crate::{en, kar, ManPage::*};
use praat_melder::{ftoa, readtext::MelderReadText, throw, Context, R};
use praat_numeros::{kar::*, str32::{a32, de32, str32coll_numberAware}};
use std::path::{Path, PathBuf};
use kManPage_type as T;

pub const MAXIMUM_LINK_LENGTH: usize = 500;
pub const ManPages_FILENAME_BUFFER_SIZE: usize = 256;
pub fn isAllowedFileNameCharacter(c: u32) -> bool { Melder_isWordCharacter(c) || c == 95 || c == 45 || c == 43 }
pub fn isSingleWordCharacter(c: u32) -> bool { Melder_isWordCharacter(c) || c == 95 }
const ARROBA: u32 = '@' as u32;
const RAYA: u32 = '|' as u32;
const ACENTO: u32 = '`' as u32;
const LLAVE: u32 = '}' as u32;
const TAB: u32 = 9;

#[derive(Default)]
pub struct ManPages {
    pub pages: Vec<ManPage>,
    pub ground: bool, pub dynamic: bool, pub executable: bool,
    pub rootDirectory: PathBuf,
    /// Lo que Praat escribe en la ventana Info: los enlaces que no llevan a ninguna parte.
    pub info: Vec<String>,
    /// Los avisos (`Melder_warning`), en orden.
    pub avisos: Vec<String>,
}

/// ¿El carácter `p` está dentro de un trígrafo de barra invertida?
fn enTrigrafo(t: &[u32], p: usize) -> bool { p > 0 && (t[p - 1] == 92 || (p > 1 && t[p - 2] == 92)) }

/// El siguiente enlace desde `p`: su texto y por dónde seguir.
pub fn ManPage_Paragraph_extractLink(par: &ManPage_Paragraph, text: &[u32], mut p: usize, verbatimAware: bool) -> R<Option<(Vec<u32>, usize)>> {
    let paragraphIsVerbatim = verbatimAware && par.couldVerbatim();
    let mut link: Vec<u32> = vec![];
    let pon = |link: &mut Vec<u32>, c: u32, que: &str| -> R<()> {
        if link.len() >= MAXIMUM_LINK_LENGTH { return throw(format!("(ManPage_Paragraph_extractLink:) Link starting with {que} is too long:\n{}", de32(text))) }
        link.push(c);
        Ok(())
    };
    loop {
        if text[p] == 0 { return Ok(None) }
        if text[p] == ARROBA && !paragraphIsVerbatim {
            if enTrigrafo(text, p) { p += 1; continue }
            if text[p + 1] == ARROBA {
                let mut from = p + 2;
                while ![ARROBA, RAYA, 0].contains(&text[from]) { pon(&mut link, text[from], "“@@”")?; from += 1 }
                // «|…@» no forma parte del enlace; «||…@» sí.
                if text[from] == RAYA {
                    let doble = text[from + 1] == RAYA;
                    from += 1 + doble as usize;
                    while text[from] != ARROBA && text[from] != 0 {
                        if doble { pon(&mut link, text[from], "“@@” and containing “||”")? }
                        from += 1;
                    }
                }
                return Ok(Some((link, from + (text[from] == ARROBA) as usize)));
            } else if text[p + 1] == ACENTO {
                let mut from = p + 2;
                link.push(ACENTO);
                while text[from] != ACENTO && text[from] != 0 { pon(&mut link, text[from], "“@`”")?; from += 1 }
                if text[from] == ACENTO { link.push(ACENTO); from += 1 }
                return Ok(Some((link, from)));
            }
            let mut from = p + 1;
            while isSingleWordCharacter(text[from]) { pon(&mut link, text[from], "“@”")?; from += 1 }
            return Ok(Some((link, from)));
        } else if text[p] == ACENTO && verbatimAware && !paragraphIsVerbatim {
            // Entre acentos graves, «@» no cuenta.
            if !enTrigrafo(text, p) {
                p += 1;
                loop {
                    if text[p] == 0 { return Ok(None) }
                    if text[p] == ACENTO { if text[p + 1] == ACENTO { p += 1 } else { break } }
                    p += 1;
                }
            }
        } else if paragraphIsVerbatim {
            if let Some(inicio) = ["\\@{", "\\#@{", "\\`{", "\\#`{"].into_iter().find(|s| en(text, p, s)) {
                let que = format!("“{inicio}”");
                let verbatimLink = inicio.contains('`');
                let mut from = p + inicio.len();
                if verbatimLink { link.push(ACENTO) }
                while ![LLAVE, RAYA, 0].contains(&text[from]) { pon(&mut link, text[from], &que)?; from += 1 }
                if text[from] == RAYA {
                    let doble = text[from + 1] == RAYA;
                    from += 1 + doble as usize;
                    while text[from] != LLAVE && text[from] != 0 {
                        if doble { pon(&mut link, text[from], &format!("{que} and containing “||”"))? }
                        from += 1;
                    }
                }
                // Los dos puntos finales son tres puntos en el título.
                if link.last() == Some(&58) {
                    link.pop();
                    for _ in 0..3 { pon(&mut link, 46, "“\\@{”")? }
                }
                if verbatimLink { link.push(ACENTO) }
                return Ok(Some((link, from + (text[from] == LLAVE) as usize)));
            }
        }
        p += 1;
    }
}
/// Todos los enlaces de un párrafo.
pub fn enlaces(par: &ManPage_Paragraph, verbatimAware: bool) -> R<Vec<String>> {
    let Some(t) = &par.text else { return Ok(vec![]) };
    let (t, mut p, mut v) = (a32(t), 0, vec![]);
    while let Some((l, q)) = ManPage_Paragraph_extractLink(par, &t, p, verbatimAware)? { v.push(de32(&l)); p = q }
    Ok(v)
}
/// Nombre de archivo de un título: «#» es «-H», «$» es «-S», «@» es «-C» y lo demás que no valga, «_». Como mucho `max` caracteres.
pub fn nombreDeArchivo(titulo: &str, max: usize) -> String {
    let mut s = String::new();
    let mut n = 0;
    for c in titulo.chars() {
        let u = c as u32;
        let que = match c { _ if isAllowedFileNameCharacter(u) => c.to_string(), '#' => "-H".into(), '$' => "-S".into(), '@' => "-C".into(), _ => "_".into() };
        for k in que.chars() { if n < max { s.push(k); n += 1 } }
    }
    s
}
fn MelderFile_exists(ruta: &str) -> bool { std::fs::metadata(ruta).is_ok_and(|m| !m.is_dir()) }
fn corta(s: &str, n: usize) -> String { s.chars().take(n).collect() }
/// `MelderFolder_getFile`, con la ruta tal como la enseña Praat en Windows.
pub fn MelderFolder_getFile(carpeta: &Path, nombre: &str) -> String {
    if carpeta.as_os_str().is_empty() { return nombre.to_string() }
    format!("{}{}{nombre}", carpeta.display(), std::path::MAIN_SEPARATOR)
}
/// `MelderFolder_relativePathToFile`: rutas completas, relativas a la carpeta y con «~/».
pub fn MelderFolder_relativePathToFile(carpeta: &Path, ruta: &str) -> String {
    if let Some(r) = ruta.strip_prefix("~/") {
        let casa = std::env::var(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).unwrap_or_default();
        let s = format!("{casa}/{r}");
        return if cfg!(windows) { s.replace('/', "\\") } else { s };
    }
    let r = if cfg!(windows) && !ruta.contains("://") { ruta.replace('/', "\\") } else { ruta.to_string() };
    let completa = if cfg!(windows) { r.contains(':') || r.starts_with("\\\\") } else { r.starts_with('/') || r.contains("://") };
    if completa || r == "<stdout>" { return r }
    let c = carpeta.display().to_string();
    if c.ends_with(std::path::MAIN_SEPARATOR) { c + &r } else { format!("{c}{}{r}", std::path::MAIN_SEPARATOR) }
}

fn resolveLinks(me: &mut ManPages, par: &ManPage_Paragraph, verbatimAware: bool) -> R<()> {
    let Some(texto) = &par.text else { return Ok(()) };
    let (t, mut p) = (a32(texto), 0);
    while let Some((link, q)) = ManPage_Paragraph_extractLink(par, &t, p, verbatimAware)? {
        p = q;
        let mut link = de32(&link);
        if let Some(sonido) = link.strip_prefix("\\FI") {
            let f = MelderFolder_relativePathToFile(&me.rootDirectory, sonido);
            if !MelderFile_exists(&f) { me.avisos.push(format!("Cannot find sound file “{f}”.")) }
        } else if let Some(guion) = link.strip_prefix("\\SC") {
            let nombre = match guion.strip_prefix('"') { Some(g) => g.split('"').next(), None => guion.split(' ').next() }.unwrap_or("");
            let f = MelderFolder_relativePathToFile(&me.rootDirectory, nombre);
            if !MelderFile_exists(&f) { me.avisos.push(format!("Cannot find script “{f}”.")) }
            me.executable = true;
        } else {
            // Un enlace a otra página: se busca su archivo y se lee.
            let n = ManPages_FILENAME_BUFFER_SIZE;
            let plano: String = link.chars().take(n - 4 - 1).map(|c| if isAllowedFileNameCharacter(c as u32) { c } else { '_' }).collect();
            let mut nombres = vec![plano + ".man"];
            let mayuscula = |s: &str, f: fn(u32) -> u32| s.chars().enumerate().map(|(i, c)| if i == 0 { kar(f(c as u32)) } else { c }).collect::<String>();
            link = mayuscula(&link, Melder_toUpperCase);
            nombres.push(corta(&format!("{link}.man"), n - 1));   // aquí Praat deja los signos raros
            let cuaderno = nombreDeArchivo(&link, n - 9) + ".praatnb";
            nombres.push(cuaderno.clone());
            nombres.push(mayuscula(&cuaderno, Melder_toLowerCase));
            for nombre in nombres {
                let f = MelderFolder_getFile(&me.rootDirectory, &nombre);
                if MelderFile_exists(&f) {
                    MelderReadText::from_file(Path::new(&f)).and_then(|mut text2| readOnePage(me, &mut text2)).context(|| format!("File “{f}”."))?;
                    break;
                }
            }
        }
    }
    Ok(())
}

/// `texgetu32`.
fn texgetu32(me: &mut MelderReadText) -> R<u32> {
    fn getUnsigned(me: &mut MelderReadText) -> R<u64> {
        let mal = |me: &MelderReadText, s: &str| throw(format!("{s} (line {}).", me.line_number()));
        let mut c = me.get_char();
        while !c.is_ascii_digit() && c != '+' {
            if c == '\0' { return mal(me, "Early end of text detected while looking for an unsigned integer") }
            if c == '!' {
                loop {
                    c = me.get_char();
                    if c == '\n' || c == '\r' { break }
                    if c == '\0' { return mal(me, "Early end of text detected in comment while looking for an unsigned integer") }
                }
            }
            for (k, s) in [('"', "a string"), ('<', "an enumerated value"), ('-', "a negative value")] {
                if c == k { return mal(me, &format!("Found {s} while looking for an unsigned integer in text")) }
            }
            while !Melder_isHorizontalOrVerticalSpace(c as u32) {
                if c == '\0' { return mal(me, "Early end of text detected in comment") }
                c = me.get_char();
            }
            c = me.get_char();
        }
        let mut b = String::new();
        loop {
            if b.len() >= 40 { return mal(me, "Found long text while searching for an unsigned integer in text") }
            if c as u32 > 127 { return mal(me, "Found strange text while looking for an unsigned integer in text") }
            b.push(c);
            c = me.get_char();
            if c == '\0' || Melder_isHorizontalOrVerticalSpace(c as u32) { break }
        }
        let d: String = b.trim_start_matches('+').chars().take_while(char::is_ascii_digit).collect();
        Ok(if d.is_empty() { 0 } else { d.parse().unwrap_or(u64::MAX) })
    }
    getUnsigned(me).and_then(|x| u32::try_from(x).or_else(|_| throw(format!("Value ({x}) out of range (0 .. 4294967295)."))))
        .context(|| "Unsigned integer not read from text file.".into())
}

fn readOnePage_man(me: &mut ManPages, text: &mut MelderReadText) -> R<()> {
    let title = text.string().context(|| "Cannot find page title.".into())?.unwrap_or_default();
    if lookUp_unsorted(me, &title).is_some() { return Ok(()) }
    // La página se añade ya, para que los enlaces la encuentren.
    let n = me.pages.len();
    me.pages.push(ManPage { title, ..Default::default() });
    let author = text.string().context(|| "Cannot find author.".into())?.unwrap_or_default();
    let date = texgetu32(text).context(|| "Cannot find date.".into())?;
    me.pages[n].signature = format!("© {author} {date}");
    me.pages[n].recordingTime = text.real().context(|| "Cannot find recording time.".into())?;
    loop {
        let tipo = match text.enumerated(T::getValue) {
            Ok(t) => T::de(t).expect("tipo de párrafo"),
            Err(e) if e.0.contains("end of text") => return Ok(()),
            Err(e) => return Err(e),
        };
        let mut par = ManPage_Paragraph::new(tipo, String::new());
        if tipo == T::SCRIPT { par.width = text.real()?; par.height = text.real()? }
        par.text = text.string().context(|| "Cannot find text.".into())?;
        me.pages[n].paragraphs.push(par.clone());
        resolveLinks(me, &par, false)?;
    }
}

fn stringHasInk(line: &[u32]) -> bool { line[Melder_findEndOfHorizontalSpace(line, 0)] != 0 }
fn cifras(s: &[u32], mut p: usize) -> usize { while (48..58).contains(&s[p]) { p += 1 } p }
fn stringStartsWithParenthesizedNumber(s: &[u32]) -> bool { s[0] == 40 && { let p = cifras(s, 1); p > 1 && s[p] == 41 } }
fn stringStartsWithNumberAndDot(s: &[u32]) -> bool {
    let mut p = 0;
    loop {
        let q = cifras(s, p);
        if q == p || s[q] != 46 { return false }
        p = q + 1;
        if Melder_isHorizontalSpace(s[p]) { return true }
    }
}
/// Una viñeta, una lista sin marca, un número o una fila de tabla.
fn empiezaElemento(l: &[u32]) -> bool {
    let e = |i: usize| Melder_isHorizontalSpace(l[i]);
    (l[0] == 44 && (e(1) || l[1] == 0)) || ([45, 42, 0x2022, 124].contains(&l[0]) && e(1))
        || stringStartsWithParenthesizedNumber(l) || stringStartsWithNumberAndDot(l)
}
/// Espacios del principio (un tabulador salta al siguiente múltiplo de 4) y dónde acaban.
fn sangria(l: &[u32]) -> (usize, usize) {
    let (mut n, mut i) = (0, 0);
    while Melder_isHorizontalSpace(l[i]) { n += if l[i] == TAB { 4 - (n & 3) } else { 1 }; i += 1 }
    (n, i)
}
fn porSangria(n: usize, t: [T; 4]) -> T { t[if n < 3 { 0 } else if n < 7 { 1 } else if n < 11 { 2 } else { 3 }] }
/// El código tal como se enseña: el tabulador del principio se quita y los demás son cuatro espacios.
fn codigo(line: &[u32]) -> ManPage_Paragraph {
    let mut s = String::new();
    for (i, &c) in line[..line.len() - 1].iter().enumerate() { if c == TAB { if i > 0 { s += "    " } } else { s.push(kar(c)) } }
    ManPage_Paragraph::new(T::CODE, s)
}
/// La línea del guion sin la marca de los enlaces, la negrita y la cursiva.
fn codigoEjecutable(line: &[u32], b: &mut String) {
    let (mut p, mut inBold, mut inItalic) = (0, false, false);
    while line[p] != 0 {
        if let Some(s) = ["\\@{", "\\`{", "\\#@{", "\\#`{"].into_iter().find(|s| en(line, p, s)) {
            p += s.len();
            let mut linkText = String::new();
            while line[p] != 0 {
                if line[p] == RAYA { linkText.clear(); if line[p + 1] == RAYA { p += 1 } } else if line[p] == LLAVE { break } else { linkText.push(kar(line[p])) }
                p += 1;
            }
            *b += &linkText;
            if line[p] == 0 { break }
        } else if en(line, p, "\\#{") { inBold = true; p += 2 } else if en(line, p, "\\%{") { inItalic = true; p += 2 } else if line[p] == LLAVE {
            if inBold { inBold = false } else if inItalic { inItalic = false } else { b.push('}') }
        } else { b.push(kar(line[p])) }
        p += 1;
    }
    b.push('\n');
}

fn readOnePage_notebook(me: &mut ManPages, text: &mut MelderReadText) -> R<()> {
    let mut lee = || text.read_line().map(|l| a32(&l));
    let Some(first) = lee() else { return throw("Empty notebook.") };
    if first[0] != 34 {
        return throw(format!("There should be a page title (starting with an opening quote) on the first line, at or around “{}”.", de32(&first)));
    }
    let Some(cierre) = first[1..].iter().rposition(|&c| c == 34).filter(|&p| p > 0) else {
        return throw("There should be a page title (starting with an closing quote) on the first line.");
    };
    let title = de32(&first[1..1 + cierre]);
    if lookUp_unsorted(me, &title).is_some() { return Ok(()) }
    let n = me.pages.len();
    me.pages.push(ManPage { title: title.clone(), verbatimAware: true, ..Default::default() });
    let Some(firma) = lee() else { return throw(format!("Missing signature line (typically author and date) in page “{title}”.")) };
    me.pages[n].signature = de32(&firma);
    // Los atributos del cuaderno: todos opcionales y en cualquier orden.
    while let Some(line) = lee() {
        let Some(colon) = line.iter().position(|&c| c == 58) else { break };
        if "Recording time".chars().take(colon).map(|c| c as u32).eq(line[..colon].iter().copied()) && colon <= 14 {
            let p = Melder_findEndOfHorizontalSpace(&line, colon + 1);
            me.pages[n].recordingTime = ftoa::atof(&de32(&line[p..]));
        }
    }
    let mut line = lee();
    while line.as_ref().is_some_and(|l| !stringHasInk(l)) { line = lee() }
    let mut previousParagraph: Option<usize> = None;
    loop {
        let Some(mut l) = line.take() else { return Ok(()) };
        while !stringHasInk(&l) { let Some(m) = lee() else { return Ok(()) }; l = m }
        let (numberOfLeadingSpaces, p) = sangria(&l);
        let l = &l[p..];
        let espacio = |i: usize| Melder_isHorizontalSpace(l[i]);
        let mut b = String::new();
        let (mut width, mut height) = (0.0, 0.001);
        let tipo;
        if numberOfLeadingSpaces == 0 && (en(l, 0, "===") || en(l, 0, "---")) {
            if let Some(i) = previousParagraph { me.pages[n].paragraphs[i].tipo = if l[0] == 61 { T::ENTRY } else { T::SUBHEADER } }
            line = lee();
            continue;
        } else if en(l, 0, "//") {
            line = lee();
            continue;
        } else if empiezaElemento(l) {
            tipo = porSangria(numberOfLeadingSpaces, [T::LIST_ITEM, T::LIST_ITEM1, T::LIST_ITEM2, T::LIST_ITEM3]);
            match l[0] {
                44 => { b.push(' '); b += &de32(&l[if l[1] == 0 { 1 } else { 2 }..]) }
                45 | 42 | 0x2022 => { b += "• "; b += &de32(&l[2..]) }
                RAYA => {
                    b.push('\t');
                    for i in 2..l.len() - 1 { b.push(if l[i] == RAYA && espacio(i - 1) && (espacio(i + 1) || l[i + 1] == 0) { '\t' } else { kar(l[i]) }) }
                }
                _ => b += &de32(l),
            }
        } else if l[0] == 58 && espacio(1) {
            tipo = porSangria(numberOfLeadingSpaces, [T::DEFINITION, T::DEFINITION1, T::DEFINITION2, T::DEFINITION3]);
            if let Some(i) = previousParagraph {
                let q = &mut me.pages[n].paragraphs[i].tipo;
                if *q == T::NORMAL || *q == T::CAPTION { *q = porSangria(numberOfLeadingSpaces, [T::TERM, T::TERM1, T::TERM2, T::TERM3]) }
            }
            b += &de32(&l[Melder_findEndOfHorizontalSpace(l, 2)..]);
        } else if l[0] == 62 && espacio(1) {
            tipo = porSangria(numberOfLeadingSpaces, [T::QUOTE, T::QUOTE1, T::QUOTE2, T::QUOTE3]);
            b += &de32(&l[Melder_findEndOfHorizontalSpace(l, 2)..]);
        } else if numberOfLeadingSpaces == 0 && l[0] == 126 && espacio(1) {
            tipo = T::EQUATION;
            b += &de32(&l[Melder_findEndOfHorizontalSpace(l, 2)..]);
        } else if numberOfLeadingSpaces == 0 && l[0] == ACENTO && !stringHasInk(&l[1..]) {
            tipo = T::SCRIPT;   // no se añade ningún párrafo SCRIPT: `b` queda vacío
            loop {
                line = lee();
                let Some(c) = &line else { break };
                if c[0] == ACENTO && !stringHasInk(&c[1..]) { line = lee(); break }
                me.pages[n].paragraphs.push(codigo(c));
            }
        } else if numberOfLeadingSpaces == 0 && l[0] == 123 {
            let tiene = |c: char| l.iter().position(|&k| k == c as u32);
            let shouldShowCode = tiene('-').is_none();
            let shouldShowOutput = tiene(';').is_none();
            if let Some(x) = tiene('x') {
                let mut w = x - 1;
                while Melder_isDecimalNumber(l[w]) || l[w] == 46 { w -= 1 }
                width = ftoa::atof(&de32(&l[w..]));
                height = ftoa::atof(&de32(&l[x + 1..]));
            } else { width = 6.0 }
            tipo = T::SCRIPT;
            let mut procedureDepth = 0;
            loop {
                let Some(c) = lee() else { return throw("Script chunk not closed.") };
                if c[0] == LLAVE { line = lee(); break }
                let mut f = Melder_findEndOfHorizontalSpace(&c, 0);
                if en(&c, f, "procedure ") { procedureDepth += 1 } else if en(&c, f, "endproc") { procedureDepth -= 1 }
                if shouldShowCode { me.pages[n].paragraphs.push(codigo(&c)) }
                if shouldShowOutput {
                    // Si algo dibuja, el trozo necesita sitio.
                    if en(&c, f, "\\@{") || en(&c, f, "\\#{") || en(&c, f, "\\#@{") { f += 3 + (c[f + 2] == ARROBA) as usize }
                    if procedureDepth == 0 && height == 0.001
                        && ["Draw", "Paint", "Axes:", "Axes}:", "Text ", "Text:", "Text}:", "Marks "].iter().any(|s| en(&c, f, s)) { height = 3.0 }
                    codigoEjecutable(&c, &mut b);
                }
            }
        } else {
            tipo = if numberOfLeadingSpaces >= 3 { T::CAPTION } else { T::NORMAL };
            b += &de32(l);
        }
        if b.is_empty() {
            // Praat sigue con el resto vacío de la línea, que se salta; tras un trozo, con la línea siguiente.
            if tipo != T::SCRIPT { line = lee() }
            continue;
        }
        let mut par = ManPage_Paragraph { width, height, ..ManPage_Paragraph::new(tipo, b) };
        if tipo != T::SCRIPT {
            // Líneas de continuación.
            loop {
                let Some(c) = lee() else { line = None; break };
                let (_, i) = sangria(&c);
                let f = &c[i..];
                if [58, 62, 0].contains(&f[0]) || empiezaElemento(f)
                    || (i == 0 && (f[0] == 123 || f[0] == 126 || (f[0] == ACENTO && !stringHasInk(&f[1..]))))
                    || ["===", "---", "//"].iter().any(|s| en(f, 0, s)) { line = Some(c); break }
                let t = par.text.as_mut().unwrap();
                t.push(' ');
                *t += &de32(f);
            }
        }
        previousParagraph = Some(me.pages[n].paragraphs.len());
        me.pages[n].paragraphs.push(par.clone());
        if me.dynamic { resolveLinks(me, &par, true)? }
    }
}
fn readOnePage(me: &mut ManPages, text: &mut MelderReadText) -> R<()> {
    let p = text.position;
    text.position = 0;
    let isNotebook = text.get_char() == '"';
    text.position = p;
    if isNotebook { readOnePage_notebook(me, text) } else { readOnePage_man(me, text) }
}

impl ManPages {
    pub fn ManPages_create() -> Self { Self::default() }
    /// `ManPages_createFromText (text, file)`: la página y, detrás, las que enlaza y están en la misma carpeta.
    pub fn ManPages_createFromText(text: &mut MelderReadText, carpeta: &Path) -> R<Self> {
        let mut me = Self { dynamic: true, rootDirectory: carpeta.to_path_buf(), ..Default::default() };
        readOnePage(&mut me, text)?;
        Ok(me)
    }
    /// La versión interna, sin buscar archivos.
    pub fn ManPages_createFromText_interno(text: &mut MelderReadText) -> R<Self> {
        let mut me = Self::default();
        readOnePage(&mut me, text)?;
        Ok(me)
    }
    /// `Data_readFromTextFile` con un archivo «ManPagesTextFile» (o un cuaderno).
    pub fn lee(archivo: &Path) -> R<Self> { let mut me = Self::default(); me.v1_readText(archivo)?; Ok(me) }
    fn v1_readText(&mut self, archivo: &Path) -> R<()> {
        let mut text = MelderReadText::from_file(archivo)?;
        let p = text.position;
        if !text.read_line().is_some_and(|l| l.contains("ManPagesTextFile")) { text.position = p }
        self.dynamic = true;
        self.rootDirectory = archivo.parent().unwrap_or(Path::new("")).to_path_buf();
        readOnePage(self, &mut text)
    }
    pub fn ManPages_addPage(&mut self, title: &str, signature: &str, paragraphs: Vec<ManPage_Paragraph>) {
        self.pages.push(ManPage { title: title.into(), signature: signature.into(), paragraphs, ..Default::default() });
    }
    pub fn ManPages_addPagesFromNotebookText(&mut self, multiplePagesText: &str) -> R<()> {
        let mut pageText = String::new();
        for line in multiplePagesText.split_inclusive('\n').map(Some).chain([None]) {
            if line.is_none_or(|l| l.starts_with("####################")) {
                if !pageText.is_empty() { readOnePage_notebook(self, &mut MelderReadText::from_text(&pageText))? }
                pageText.clear();
            } else if let Some(l) = line {
                pageText += l;
                if !l.ends_with('\n') { pageText.push('\n') }
            }
        }
        Ok(())
    }
    /// Para el editor de cuadernos: devuelve la página en la que está el cursor.
    pub fn ManPages_addPagesFromNotebookReader(&mut self, reader: &mut MelderReadText, startOfSelection: i64, _endOfSelection: i64) -> R<i64> {
        let (mut foundFirstPage, mut leidos, mut startingPage, mut numberOfPages) = (false, 0, -1, 0);
        let mut pageText = String::new();
        loop {
            let line = reader.read_line();
            if startingPage == -1 {
                leidos += line.as_ref().map_or(0, |l| l.chars().count() as i64) + 1;
                if leidos >= startOfSelection { startingPage = numberOfPages }
            }
            match line {
                Some(l) if !l.starts_with("####################") => {
                    if l.starts_with(")~~~\"") { return Ok(startingPage) }
                    if foundFirstPage { pageText += &l; pageText.push('\n') }
                }
                line => {
                    if !foundFirstPage && line.is_none() { return throw("Empty notebook (no line starting with “####################”.") }
                    foundFirstPage = true;
                    if !pageText.is_empty() { readOnePage_notebook(self, &mut MelderReadText::from_text(&pageText))? }
                    if line.is_none() { return Ok(startingPage) }
                    pageText.clear();
                    numberOfPages += 1;
                }
            }
        }
    }
    pub fn invalidateCache(&mut self) { for p in &mut self.pages { p.invalidateCache() } }
}

fn pageCompare(a: &str, b: &str) -> bool { str32coll_numberAware(a, b, true) < 0 }
fn cambiaInicial(title: &str, soloSubir: bool) -> Option<String> {
    let c = title.chars().next()? as u32;
    let n = if Melder_isLowerCaseLetter(c) { Melder_toUpperCase(c) } else if !soloSubir && Melder_isUpperCaseLetter(c) { Melder_toLowerCase(c) } else { return None };
    Some(std::iter::once(kar(n)).chain(title.chars().take(299).skip(1)).collect())
}
fn lookUp_unsorted(me: &ManPages, title: &str) -> Option<usize> {
    let busca = |t: &str| me.pages.iter().position(|p| p.title == t);
    busca(title).or_else(|| busca(&cambiaInicial(title, true)?))
}
fn lookUp_sorted(me: &ManPages, title: &str) -> Option<usize> {
    let busca = |t: &str| {
        let i = me.pages.partition_point(|p| pageCompare(&p.title, t));
        (me.pages.get(i)?.title == t).then_some(i)
    };
    busca(title).or_else(|| busca(&cambiaInicial(title, false)?))
}
/// Ordena las páginas y une los enlaces. Los que no llevan a ninguna parte quedan en `info` y `avisos`.
fn grind(me: &mut ManPages) -> R<()> {
    // Praat.exe usa el std::sort de libc++: decide qué página queda delante cuando dos tienen el mismo título (hay tres).
    praat_numeros::std_sort::std_sort(&mut me.pages, |a, b| pageCompare(&a.title, &b.title));
    for p in &mut me.pages { p.linksHither.clear(); p.linksThither.clear() }
    let mut ndangle = 0;
    for ipage in 0..me.pages.len() {
        let mut destinos = vec![];
        let page = &me.pages[ipage];
        for par in &page.paragraphs {
            for link in enlaces(par, page.verbatimAware)? {
                if link.starts_with("\\FI") || link.starts_with("\\SC") { continue }
                match lookUp_sorted(me, &link) {
                    None => { me.info.push(format!("Page “{}” contains a dangling link to “{link}”.", page.title)); ndangle += 1 }
                    Some(j) => if !destinos.contains(&j) { destinos.push(j) },
                }
            }
        }
        for &j in &destinos { me.pages[j].linksHither.push(ipage) }
        me.pages[ipage].linksThither = destinos;
    }
    if ndangle > 0 { me.avisos.push(format!("(ManPages::grind:) {ndangle} dangling links encountered. See console window.")) }
    me.ground = true;
    Ok(())
}
impl ManPages {
    pub fn muele(&mut self) -> R<()> { if self.ground { Ok(()) } else { grind(self) } }
    pub fn ManPages_uniqueLinksHither(&self, ipage: usize) -> usize {
        let p = &self.pages[ipage];
        p.linksHither.iter().filter(|l| !p.linksThither.contains(l)).count()
    }
    /// Índice desde 0. La inicial puede ir en mayúscula o en minúscula.
    pub fn ManPages_lookUp(&mut self, title: &str) -> R<Option<usize>> { self.muele()?; Ok(lookUp_sorted(self, title)) }
    pub fn ManPages_lookUp_caseSensitive(&mut self, title: &str) -> R<Option<usize>> { self.muele()?; Ok(self.pages.iter().position(|p| p.title == title)) }
    pub fn ManPages_getTitles(&mut self) -> R<Vec<&str>> { self.muele()?; Ok(self.pages.iter().map(|p| &*p.title).collect()) }
}

/// Como `ManPages::lee`, con los avisos que Praat enseña aunque la lectura acabe en error.
pub fn lee_con_avisos(archivo: &Path) -> (Vec<String>, R<ManPages>) {
    let mut me = ManPages::default();
    let r = me.v1_readText(archivo);
    (me.avisos.clone(), r.map(|_| me))
}
/// El manual de Praat: todas las páginas de paginas/, en el orden en que Praat las añade.
pub fn manualDePraat() -> R<ManPages> {
    let mut me = ManPages::default();
    for (nombre, texto) in crate::paginas::PAGINAS { anade(&mut me, texto).context(|| format!("Manual “{nombre}”."))? }
    Ok(me)
}
fn anade(me: &mut ManPages, texto: &str) -> R<()> {
    fn des(s: &str) -> String {
        let (mut r, mut c) = (String::with_capacity(s.len()), s.chars());
        while let Some(k) = c.next() { r.push(if k != '\\' { k } else { match c.next() { Some('n') => '\n', Some('t') => '\t', _ => '\\' } }) }
        r
    }
    let mal = || throw("Formato de páginas no válido.");
    let mut l = texto.split_inclusive('\n').map(|x| x.strip_suffix('\n').unwrap_or(x)).skip_while(|x| x.starts_with('#'));
    let mut pagina: Option<(String, String, Vec<ManPage_Paragraph>)> = None;
    while let Some(x) = l.next() {
        let c: Vec<&str> = x.split('\t').collect();
        if c[0] != "p" { if let Some((t, f, p)) = pagina.take() { me.ManPages_addPage(&t, &f, p) } }
        match (c[0], c.len()) {
            ("P", 3) => pagina = Some((des(c[1]), des(c[2]), vec![])),
            ("p", 6) => {
                let (Some(p), Some(tipo), Ok(width), Ok(height)) = (&mut pagina, T::TODOS.iter().find(|t| t.nombre() == c[1]), c[2].parse(), c[3].parse()) else { return mal() };
                p.2.push(ManPage_Paragraph { tipo: *tipo, text: (c[5] != "\\N").then(|| des(c[5])), width, height, draw: (c[4] != "-").then(|| c[4].into()), cacheInfo: None });
            }
            ("Q", 2) => {
                let Ok(n) = c[1].parse() else { return mal() };
                me.ManPages_addPagesFromNotebookText(&l.by_ref().take(n).collect::<Vec<_>>().join("\n"))?;
            }
            _ => return mal(),
        }
    }
    if let Some((t, f, p)) = pagina { me.ManPages_addPage(&t, &f, p) }
    Ok(())
}
