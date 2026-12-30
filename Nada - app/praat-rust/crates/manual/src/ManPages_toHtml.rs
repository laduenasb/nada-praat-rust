// SPDX-License-Identifier: GPL-3.0-or-later
//! sys/ManPages_toHtml.cpp. Copyright (C) 1996-2025 Paul Boersma.
use crate::{en, kar, ManPage::*, ManPages::*};
use praat_melder::{ftoa, throw, R};
use praat_numeros::{kar::*, longchar::{Longchar_getInfo, Longchar_nativize}, str32::{a32, de32}};
use std::path::Path;
use kManPage_type as T;

pub const LONGEST_FILE_NAME: usize = 55;
const PNG_RESOLUTION: i32 = 300;

/// Quien hace los dibujos de las páginas en archivos PNG. Sin él, el HTML los nombra igual, pero no se crean.
pub trait Dibujante {
    /// `png`: nombre del archivo; el párrafo es un PICTURE (con el nombre de su función en `draw`) o un SCRIPT ya ejecutado (`trozo`: su índice).
    fn dibuja(&mut self, png: &str, resolucion: i32, trozo: usize, par: &ManPage_Paragraph) -> R<()>;
}

const N3: &str = "&nbsp;&nbsp;&nbsp;";
/// `stylesInfo`: lo que va delante y detrás de cada tipo de párrafo.
fn stylesInfo(t: T) -> (String, &'static str) {
    let r = |n| N3.repeat(n);
    let c = |n: usize| (format!("<code>{}", "   ".repeat(n)), "<br></code>");
    let q = |em: i32| (format!("<p style=\"position:relative;padding-left:{em}em;font-size:86%\">"), "</font></p>");
    match t {
        T::INTRO | T::NORMAL | T::PROTOTYPE | T::PICTURE | T::SCRIPT => ("<p>".into(), "</p>"),
        T::ENTRY => ("<h2>".into(), "</h2>"),
        T::LIST_ITEM => ("<dd style=\"position:relative;padding-left:1em;text-indent:-2em\">".into(), "</dd>"),
        T::LIST_ITEM1 | T::DEFINITION1 => (format!("<dd>{}", r(1)), "</dd>"),
        T::LIST_ITEM2 | T::DEFINITION2 => (format!("<dd>{}", r(2)), "</dd>"),
        T::LIST_ITEM3 | T::DEFINITION3 => (format!("<dd>{}", r(3)), "</dd>"),
        T::TERM => ("<dt>".into(), ""),
        T::TERM1 => (format!("<dt>{}", r(1)), ""),
        T::TERM2 => (format!("<dt>{}", r(2)), ""),
        T::TERM3 => (format!("<dt>{}", r(3)), ""),
        T::DEFINITION => ("<dd>".into(), "</dd>"),
        T::CODE => c(1), T::CODE1 => c(2), T::CODE2 => c(3), T::CODE3 => c(4), T::CODE4 => c(5), T::CODE5 => c(6),
        T::EQUATION => ("<table width=\"100%\" style=\"white-space:pre-wrap\"><tr><td align=middle>".into(), "</table>"),
        T::CAPTION => ("<p style=\"position:relative;padding-left:4em;text-indent:-2em;font-size:86%\">".into(), "</font></p>"),
        T::QUOTE => q(4), T::QUOTE1 => q(8), T::QUOTE2 => q(12), T::QUOTE3 => q(16),
        T::SUBHEADER => ("<h3>".into(), "</h3>"),
    }
}

/// `<a href="enlace.html">linkText</a>`
fn writeLinkAsHtml(me: &mut ManPages, link: &str, linkText: &str, b: &mut String, pageTitle: &str) -> R<()> {
    *b += "<a href=\"";
    if let Some(archivo) = link.strip_prefix("\\FI") { *b += archivo } else {
        let Some(n) = me.ManPages_lookUp(link)? else { return throw(format!("No such manual page: {link} (from page “{pageTitle}”).")) };
        // La inicial del enlace puede no ser la del título.
        let link: String = me.pages[n].title.chars().take(1).chain(link.chars().skip(1)).collect();
        let mut q = 0;
        if me.ManPages_lookUp_caseSensitive(&link)?.is_none() {
            b.extend(link.chars().next().map(|c| kar(Melder_toUpperCase(c as u32))));
            q = 1;
        }
        // Aquí se cuentan los caracteres del título, no los del nombre de archivo.
        for c in link.chars().take(LONGEST_FILE_NAME).skip(q) { *b += &nombreDeArchivo(c.encode_utf8(&mut [0; 4]), 2) }
        if link.is_empty() { b.push('_') }
        *b += ".html";
    }
    *b += &format!("\">{linkText}</a>");
    Ok(())
}
fn codificado(c: u32) -> String { if c < 127 { kar(if c == 0 { 63 } else { c }).to_string() } else { format!("&#{};", c as i32) } }
/// El carácter de un trígrafo; un espacio si no existe (la primera fila de la tabla).
fn trigrafo(p1: u32, p2: u32) -> u32 {
    if Longchar_getInfo(p1, p2) == 0 { return 32 }
    Longchar_nativize(&de32(&[92, p1, p2]), false).chars().next().map_or(32, |c| c as u32)
}
fn seguro(c: u32) -> Option<&'static str> { match c { 60 => Some("&lt;"), 62 => Some("&gt;"), 38 => Some("&amp;"), _ => None } }

/// Lo que un trozo escribió en la ventana Info. Devuelve si hubo un error.
fn escribeSalida(info: &str, b: &mut String) -> bool {
    *b += "<code style=\"color:red\">=&gt;</code><br>\n";
    let (mut fila, mut hasError) = (0, false);
    let info = a32(info);
    let mut lineas: Vec<&[u32]> = info[..info.len() - 1].split(|&c| Melder_isEndOfLine(c)).collect();
    lineas.pop();   // lo que queda sin salto de línea no se enseña
    for l in lineas {
        let s = de32(l);
        hasError |= s.contains("**AN ERROR OCCURRED IN THIS CODE CHUNK:**") || s.contains("**ERROR** This code chunk was not run,");
        let isTableRow = l.contains(&9);
        if hasError { *b += "<code style=\"color:red\">   " } else if isTableRow {
            *b += if fila == 0 { "<code><table cellpadding=0 style='text-align:center;border-spacing:0'>\n<tr><th>" } else { "<tr><td>" };
            fila += 1;
        } else {
            if fila > 0 { *b += "</table></code>\n"; fila = 0 }
            *b += "<code>   ";
        }
        let (mut inBold, mut inItalic) = (false, false);
        let cierra = |b: &mut String, inBold: &mut bool, inItalic: &mut bool| {
            if *inBold { *inBold = false; *b += "</b>"; true } else if *inItalic { *inItalic = false; *b += "</i>"; true } else { false }
        };
        let mut p = 0;
        while p < l.len() {
            if l[p] == 9 {
                cierra(b, &mut inBold, &mut inItalic);
                *b += if fila == 1 { "<th>" } else { "<td>" };
            } else if en(l, p, "\\#{") { inBold = true; *b += "<b>"; p += 2 } else if en(l, p, "\\%{") { inItalic = true; *b += "<i>"; p += 2 } else if l[p] == 125 {
                if !cierra(b, &mut inBold, &mut inItalic) { b.push('}') }
            } else { b.push(kar(l[p])) }
            p += 1;
        }
        if inBold { *b += "</b>" }
        if inItalic { *b += "</i>" }
        *b += if isTableRow { "</tr>\n" } else { "<br></code>\n" };
    }
    if !hasError && fila > 0 { *b += "</table></code>\n" }
    hasError
}

fn writeVerbatim(me: &mut ManPages, t: &[u32], titulo: &str, b: &mut String) -> R<()> {
    let mut p = 0;
    while t[p] != 0 {
        if let Some((inicio, marca)) = [("\\#{", "b"), ("\\%{", "i")].into_iter().find(|x| en(t, p, x.0)) {
            p += inicio.len();
            *b += &format!("<{marca}>");
            while t[p] != 125 && t[p] != 0 { b.push(kar(t[p])); p += 1 }
            *b += &format!("</{marca}>");
            if t[p] != 0 { p += 1 }
        } else if let Some(inicio) = ["\\@{", "\\#@{", "\\`{", "\\#`{"].into_iter().find(|s| en(t, p, s)) {
            p += inicio.len();
            let (isBold, isVerbatim) = (inicio.contains('#'), inicio.contains('`'));
            if isBold { *b += "<b>" }
            let (mut link, mut linkText) = (String::from(if isVerbatim { "`" } else { "" }), String::new());
            while t[p] != 125 && t[p] != 0 {
                if t[p] == 124 && t[p + 1] == 124 { p += 2; linkText.clear() } else { link.push(kar(t[p])); linkText.push(kar(t[p])); p += 1 }
            }
            if t[p] != 0 { p += 1 }
            if link.ends_with(':') { link.pop(); link += "..." }
            if isVerbatim { link.push('`') }
            writeLinkAsHtml(me, &link, &linkText, b, titulo)?;
            if isBold { *b += "</b>" }
        } else {
            match seguro(t[p]) { Some(s) => *b += s, None => b.push(kar(t[p])) }
            p += 1;
        }
    }
    Ok(())
}

/// Las marcas de estilo abiertas; pasan de un párrafo a otro solo `inSmall`.
#[derive(Default)]
struct Estado { inItalic: bool, inBold: bool, inSub: bool, inCode: bool, inSuper: bool, inSmall: bool, wordItalic: bool, wordBold: bool, wordCode: bool, letterSub: bool, letterSuper: bool }
impl Estado {
    fn cierraPalabra(&mut self, b: &mut String) {
        if std::mem::take(&mut self.wordItalic) { *b += "</i>" }
        if std::mem::take(&mut self.wordBold) { *b += "</b>" }
    }
    fn cierraTodo(&mut self, b: &mut String) {
        let Self { inItalic, inBold, inSub, inCode, inSuper, inSmall, wordItalic, wordBold, wordCode, letterSub, letterSuper } = *self;
        for (si, s) in [(inItalic || wordItalic, "</i>"), (inBold || wordBold, "</b>"), (inCode || wordCode, "</font></code>"), (inSub || letterSub, "</sub>"), (inSuper || letterSuper, "</sup>")] {
            if si { *b += s }
        }
        *self = Self { inSmall, ..Default::default() };
    }
}

const CODIGO: &str = "<code><font size=+1>";
const FIN_CODIGO: &str = "</font></code>";

/// El texto corrido, desde `p`.
fn writeRunning(me: &mut ManPages, t: &[u32], mut p: usize, inTable: bool, mut inPromptedTable: bool, e: &mut Estado, titulo: &str, b: &mut String) -> R<()> {
    let hasta = |p: &mut usize, b: &mut String| {   // hasta el acento grave que cierra
        while t[*p] != 96 && t[*p] != 0 { b.push(kar(t[*p])); *p += 1 }
        if t[*p] != 0 { *p += 1 }
    };
    while t[p] != 0 {
        // Un trígrafo de letra no acaba la palabra.
        let acaba = !isSingleWordCharacter(t[p]) && !(t[p] == 92 && t[p + 1] != 0 && t[p + 2] != 0 && isSingleWordCharacter(trigrafo(t[p + 1], t[p + 2])));
        if acaba {
            e.cierraPalabra(b);
            if std::mem::take(&mut e.wordCode) { *b += FIN_CODIGO }
        }
        let doble = |c: char| t[p + 1] == c as u32;
        match kar(t[p]) {
            '@' => {
                let (mut link, mut linkText) = (String::new(), String::new());
                if doble('@') {
                    p += 2;
                    while ![64, 124, 0].contains(&t[p]) { link.push(kar(t[p])); p += 1 }
                    if t[p] == 124 {
                        if t[p + 1] == 124 {
                            let mut p2 = p + 2;
                            while t[p2] != 64 && t[p2] != 0 { link.push(kar(t[p2])); p2 += 1 }
                            p += 2;
                        } else { p += 1 }
                        while t[p] != 64 && t[p] != 0 {
                            if t[p] == 94 {
                                if e.inSuper { linkText += "</sup>"; e.inSuper = false; p += 1 } else if t[p + 1] == 94 { linkText += "<sup>"; e.inSuper = true; p += 2 } else { linkText += "<sup>"; e.letterSuper = true; p += 1 }
                            } else {
                                let c = if t[p] == 92 { p += 2; trigrafo(t[p - 1], t[p]) } else { t[p] };
                                linkText += &codificado(c);
                                p += 1;
                                if std::mem::take(&mut e.letterSuper) { linkText += "</sup>" }
                            }
                        }
                    } else { linkText = link.clone() }
                    if t[p] != 0 { p += 1 }
                } else if doble('`') {
                    p += 2;
                    let mut s = String::new();
                    hasta(&mut p, &mut s);
                    link = format!("`{s}`");
                    linkText = format!("<b>{CODIGO}{s}{FIN_CODIGO}</b>");
                } else {
                    p += 1;
                    while isSingleWordCharacter(t[p]) { link.push(kar(t[p])); p += 1 }
                    linkText = link.clone();
                }
                writeLinkAsHtml(me, &link, &linkText, b, titulo)?;
            }
            '%' => if doble('`') { p += 2; *b += "<i>"; *b += CODIGO; hasta(&mut p, b); *b += FIN_CODIGO; *b += "</i>" }
                else if e.inItalic { *b += "</i>"; e.inItalic = false; p += 1 }
                else if doble('%') { *b += "<i>"; e.inItalic = true; p += 2 }
                else if doble('#') { *b += "<i><b>"; e.wordItalic = true; e.wordBold = true; p += 2 }
                else { *b += "<i>"; e.wordItalic = true; p += 1 },
            '_' => {
                e.cierraPalabra(b);
                if e.inSub { *b += "</sub>"; e.inSub = false; p += 1 }
                else if doble('_') { *b += "<sub>"; e.inSub = true; p += 2 }
                else { *b += "<sub>"; e.letterSub = true; p += 1 }
            }
            '#' => if doble('`') { p += 2; *b += "<b>"; *b += CODIGO; hasta(&mut p, b); *b += FIN_CODIGO; *b += "</b>" }
                else if e.inBold { *b += "</b>"; e.inBold = false; p += 1 }
                else if doble('#') { *b += "<b>"; e.inBold = true; p += 2 }
                else if doble('%') { *b += "<b><i>"; e.wordBold = true; e.wordItalic = true; p += 2 }
                else { *b += "<b>"; e.wordBold = true; p += 1 },
            '$' => if e.inCode { *b += FIN_CODIGO; e.inCode = false; p += 1 } else {
                *b += CODIGO;
                if doble('$') { e.inCode = true; p += 2 }
                else if doble('%') { *b += "<i>"; e.wordCode = true; e.wordItalic = true; p += 2 }
                else if doble('#') { *b += "<b>"; e.wordCode = true; e.wordBold = true; p += 2 }
                else { e.wordCode = true; p += 1 }
            },
            '`' => { p += 1; *b += CODIGO; hasta(&mut p, b); *b += FIN_CODIGO }
            '^' => if e.inSuper { *b += "</sup>"; e.inSuper = false; p += 1 }
                else if doble('^') { *b += "<sup>"; e.inSuper = true; p += 2 }
                else { *b += "<sup>"; e.letterSuper = true; p += 1 },
            '}' => { *b += if std::mem::take(&mut e.inSmall) { "</font>" } else { "}" }; p += 1 }
            '\\' if en(t, p, "\\s{") => { *b += "<font size=-1>"; e.inSmall = true; p += 3 }
            '\t' if inTable => { if !std::mem::take(&mut inPromptedTable) { *b += "<td width=100 align=middle>" } p += 1 }
            '<' | '>' | '&' => { *b += seguro(t[p]).unwrap(); p += 1 }
            _ => {
                if t[p] == 92 && t[p + 1] != 0 && t[p + 2] != 0 { *b += &codificado(trigrafo(t[p + 1], t[p + 2])); p += 3 } else { *b += &codificado(t[p]); p += 1 }
                if std::mem::take(&mut e.letterSub) { e.cierraPalabra(b); *b += "</sub>" }
                if std::mem::take(&mut e.letterSuper) { e.cierraPalabra(b); *b += "</sup>" }
            }
        }
    }
    Ok(())
}

/// `archivo`: el nombre del HTML, del que salen los de los dibujos.
fn writeParagraphsAsHtml(me: &mut ManPages, interprete: Option<&mut dyn Interprete>, mut dibujante: Option<&mut dyn Dibujante>, archivo: &str, ipage: usize, b: &mut String) -> R<()> {
    let carpeta = me.rootDirectory.clone();
    let carpeta: Option<&Path> = (!carpeta.as_os_str().is_empty()).then_some(&carpeta);
    if let Some(aviso) = ManPage_runAllChunksToCache(&mut me.pages[ipage], interprete, carpeta)? { me.avisos.push(aviso) }
    let (titulo, paragraphs) = (me.pages[ipage].title.clone(), me.pages[ipage].paragraphs.clone());
    let base = archivo.strip_suffix(".html").unwrap_or(archivo);
    let (mut numberOfPictures, mut inList) = (0, false);
    let mut e = Estado::default();
    for (ipar, par) in paragraphs.iter().enumerate() {
        if par.tipo == T::PICTURE || par.tipo == T::SCRIPT {
            if par.tipo == T::SCRIPT {
                let info = par.cacheInfo.as_deref().unwrap_or("");
                if !info.is_empty() && escribeSalida(info, b) || par.height == 0.001 { continue }
            }
            numberOfPictures += 1;
            let png = format!("{base}_{numberOfPictures}.png");
            if let Some(d) = &mut dibujante { d.dibuja(&png, PNG_RESOLUTION, ipar, par)? }
            *b += &format!("<p align=middle><img height={} width={} src={png}></p>", ftoa::double(par.height * 100.0), ftoa::double(par.width * 100.0));
            continue;
        }
        let (htmlIn, htmlOut) = stylesInfo(par.tipo);
        if par.tipo.esListItem() || par.tipo.esTerm() || par.tipo.esDefinition() {
            if !inList { *b += "<dl>\n"; inList = true }
        } else if std::mem::take(&mut inList) { *b += "</dl>\n" }
        *b += &htmlIn;
        let t = a32(par.text.as_deref().unwrap_or(""));
        let mut p = 0;
        let (inTable, mut inPromptedTable) = (t.contains(&9), false);
        if inTable {
            *b += "<table border=0 cellpadding=0 cellspacing=0><tr><td width=100 align=";
            if t[0] == 9 { *b += "middle>"; p = 1 } else { *b += "left>"; inPromptedTable = true }
        }
        if par.couldVerbatim() {
            writeVerbatim(me, &t[p..], &titulo, b)?;
        } else {
            while t[p] == 32 { *b += "&nbsp;"; p += 1 }
            writeRunning(me, &t, p, inTable, inPromptedTable, &mut e, &titulo, b)?;
            e.cierraTodo(b);
            if inTable { *b += "</table>" }
        }
        *b += htmlOut;
        b.push('\n');
    }
    if inList { *b += "</dl>\n" }
    Ok(())
}

fn writeTitleAsHtml(title: &str, b: &mut String) {
    let titleHasToBeVerbatim = title.starts_with('`');
    let t = if titleHasToBeVerbatim { let mut c = title[1..].chars(); c.next_back(); c.as_str() } else { title };
    *b += &format!("<html><head><meta name=\"robots\" content=\"index,follow\"><meta http-equiv=\"Content-Type\" content=\"text/html; charset=utf-8\">\n\
        <title>{t}</title>\n<style>\n   td {{ padding-left: 5pt; padding-right: 5pt; }}\n   th {{ padding-left: 5pt; padding-right: 5pt; }}\n   \
        code {{ white-space: pre-wrap; }}\n   dd {{ white-space: pre-wrap; }}\n</style>\n</head><body bgcolor=\"#FFFFFF\">\n\n\
        <table border=0 cellpadding=0 cellspacing=0><tr><td bgcolor=\"#CCCC00\"><table border=4 cellpadding=9><tr><td align=middle bgcolor=\"#000000\">\
        <font face=\"{}\" size=6 color=\"#999900\"><b>\n{t}\n</b></font></table></table>\n", if titleHasToBeVerbatim { "Monaco,Courier" } else { "Palatino,Times" });
}

/// La página `ipage` (desde 0) en HTML. `archivo`: el nombre del HTML.
pub fn writePageAsHtml(me: &mut ManPages, interprete: Option<&mut dyn Interprete>, dibujante: Option<&mut dyn Dibujante>, archivo: &str, ipage: usize) -> R<String> {
    me.muele()?;
    let mut b = String::new();
    writeTitleAsHtml(&me.pages[ipage].title, &mut b);
    writeParagraphsAsHtml(me, interprete, dibujante, archivo, ipage, &mut b)?;
    let page = &me.pages[ipage];
    if me.ManPages_uniqueLinksHither(ipage) > 0 {
        if page.paragraphs.last().and_then(|p| p.text.as_deref()).is_some_and(|t| !t.is_empty() && !t.ends_with(':')) { b += "<h3>Links to this page</h3>\n" }
        b += "<ul>\n";
        for link in page.linksHither.iter().filter(|l| !page.linksThither.contains(l)) {
            let title = &me.pages[*link].title;
            b += "<li><a href=\"";
            for c in title.chars().take(LONGEST_FILE_NAME) { b += &nombreDeArchivo(c.encode_utf8(&mut [0; 4]), 2) }
            if title.is_empty() { b.push('_') }
            b += &match title.strip_prefix('`') {
                Some(t) => format!(".html\">{CODIGO}{}{FIN_CODIGO}</a>\n", t.strip_suffix('`').unwrap_or(t)),
                None => format!(".html\">{title}</a>\n"),
            };
        }
        b += "</ul>\n";
    }
    b += &format!("<hr>\n<address>\n\t<p>{}</p>\n</address>\n</body>\n</html>\n", page.signature);
    Ok(b)
}
/// El nombre con que `ManPages_writeAllToHtmlDir` guarda una página.
pub fn nombreHtml(title: &str) -> String {
    let s = nombreDeArchivo(title, ManPages_FILENAME_BUFFER_SIZE - 9);
    let s: String = if s.is_empty() { "_".into() } else { s.chars().take(LONGEST_FILE_NAME).collect() };
    s + ".html"
}
pub fn ManPages_writeOneToHtmlFile(me: &mut ManPages, interprete: Option<&mut dyn Interprete>, dibujante: Option<&mut dyn Dibujante>, ipage: usize, archivo: &Path) -> R<()> {
    let nombre = archivo.file_name().unwrap_or_default().to_string_lossy();
    let b = writePageAsHtml(me, interprete, dibujante, &nombre, ipage)?;
    escribe(archivo, &b)
}
/// MelderFile_writeText: UTF-8 sin marca y, en Windows, con «\r\n» (comprobado con un archivo de Praat.exe).
pub fn escribe(archivo: &Path, b: &str) -> R<()> {
    let b = if cfg!(windows) { b.replace('\n', "\r\n") } else { b.into() };
    std::fs::write(archivo, b).or_else(|_| throw(format!("Cannot create file “{}”.", archivo.display())))
}
/// La página ya guardada dice lo mismo: no se vuelve a escribir.
pub fn igual(archivo: &Path, b: &str) -> bool { std::fs::read_to_string(archivo).is_ok_and(|v| v.replace("\r\n", "\n") == b) }
/// Guarda todas las páginas; las que ya están iguales no se vuelven a escribir.
pub fn ManPages_writeAllToHtmlDir(me: &mut ManPages, mut interprete: Option<&mut dyn Interprete>, mut dibujante: Option<&mut dyn Dibujante>, carpeta: &Path) -> R<()> {
    me.muele()?;
    for ipage in 0..me.pages.len() {
        let nombre = nombreHtml(&me.pages[ipage].title);
        let b = writePageAsHtml(me, interprete.as_mut().map(|x| &mut **x as &mut dyn Interprete), dibujante.as_mut().map(|x| &mut **x as &mut dyn Dibujante), &nombre, ipage)?;
        let archivo = carpeta.join(&nombre);
        if !igual(&archivo, &b) { escribe(&archivo, &b)? }
    }
    Ok(())
}
