// SPDX-License-Identifier: GPL-3.0-or-later
//! sys/HyperPage.cpp y sys/HyperPage.h, sin la ventana. Copyright (C) 1996-2025 Paul Boersma.
//! Quien dibuje pone un `Graphics` (las mismas órdenes que Graphics_*) y recoge los enlaces de `links`.
use crate::ManPage::{kManPage_type as T, ManPage_Paragraph};
use praat_melder::R;
use praat_numeros::kar::Melder_isEndOfLine;

pub const PAGE_HEIGHT: f64 = 320.0;
pub const SCREEN_HEIGHT: f64 = 18.0;
const PAPER_TOP: f64 = 12.0;
const TOP_MARGIN: f64 = 0.8;
const BOTTOM_MARGIN: f64 = 0.5;
pub const HyperPage_ADD_BORDER: u32 = 1;
pub const HyperPage_USE_ENTRY_HINT: u32 = 2;
pub const HyperPage_EXECUTABLE: u32 = 4;
const BOLD: i32 = 1;
const ITALIC: i32 = 2;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fuente { Times, Helvetica, Courier }
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Color { Black, Red, Magenta }
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Horizontal { LEFT, CENTRE, RIGHT }
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Vertical { BOTTOM, TOP }
/// Un enlace en la pantalla, en píxeles.
#[derive(Clone, Debug, PartialEq)]
pub struct HyperLink { pub name: String, pub x1DC: f64, pub x2DC: f64, pub y1DC: f64, pub y2DC: f64 }

/// Lo que hace falta de Graphics.
pub trait Graphics {
    fn setFont(&mut self, fuente: Fuente);
    fn setFontSize(&mut self, puntos: f64);
    fn setFontStyle(&mut self, estilo: i32);
    fn setWrapWidth(&mut self, ancho: f64);
    fn setSecondIndent(&mut self, sangria: f64);
    fn setTextAlignment(&mut self, h: Horizontal, v: Vertical);
    fn setColour(&mut self, color: Color);
    fn setLineWidth(&mut self, ancho: f64);
    fn line(&mut self, x1: f64, y1: f64, x2: f64, y2: f64);
    /// `Graphics_text`; devuelve los enlaces que contiene (`Graphics_getLinks`).
    fn text(&mut self, x: f64, y: f64, texto: &str) -> Vec<HyperLink>;
    /// La altura a la que quedó el texto, que puede ocupar varias líneas.
    fn inqTextY(&self) -> f64;
    fn clearWs(&mut self);
    fn nextSheetOfPaper(&mut self);
    /// Llama a la función de dibujo del párrafo PICTURE en ese rectángulo (x1, x2, y1, y2) y deja la ventana y la alineación como estaban.
    fn picture(&mut self, par: &ManPage_Paragraph, donde: [f64; 4]) -> R<()>;
    /// Repite el dibujo guardado del trozo en ese rectángulo, con la ventana de dibujo de `ancho` por `alto` pulgadas.
    /// Al imprimir, Praat 7.0.04 no dibuja nada aquí («BUG: implement»).
    fn script(&mut self, par: &ManPage_Paragraph, donde: [f64; 4], imprimiendo: bool) -> R<()>;
}

#[derive(Clone, Debug)]
pub struct Cabeceras { pub inside: String, pub middle: String, pub outside: String }
/// Datos de la impresión.
#[derive(Clone, Debug)]
pub struct Impresion { pub header: Cabeceras, pub footer: Cabeceras, pub mirror: bool, pub d_printingPageNumber: i64, /** 13 - alto del papel / resolución */ pub paperBottom: f64 }

pub struct HyperPage {
    pub font: Fuente, pub fontSize: f64,
    pub rightMargin: f64, pub d_x: f64, pub d_y: f64, pub previousBottomSpacing: f64,
    pub links: Vec<HyperLink>,
    pub impresion: Option<Impresion>,
    /// Quintos de pulgada desde arriba.
    pub top: f64,
    pub entryHint: Option<String>, pub entryPosition: f64,
    pub history: [Option<String>; 20],
    pub historyPointer: usize,
    pub optionalCurrentPageTitle: Option<String>,
}
impl Default for HyperPage {
    fn default() -> Self {
        Self { font: Fuente::Times, fontSize: 12.0, rightMargin: 0.0, d_x: 0.0, d_y: 0.0, previousBottomSpacing: 0.0, links: vec![], impresion: None, top: 0.0,
            entryHint: None, entryPosition: 0.0, history: Default::default(), historyPointer: 0, optionalCurrentPageTitle: None }
    }
}

/// Cómo se escribe un párrafo: tamaño relativo, estilo, distancia mínima al pie, x, sangría de las demás líneas, espacio encima y debajo.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Estilo { pub courier: bool, pub size: f64, pub style: i32, pub minFooterDistance: f64, pub x: f64, pub secondIndent: f64, pub topSpacing: f64, pub bottomSpacing: f64, pub method: u32 }
const fn e(size: f64, style: i32, minFooterDistance: f64, x: f64, secondIndent: f64, topSpacing: f64, bottomSpacing: f64, method: u32) -> Estilo {
    Estilo { courier: false, size, style, minFooterDistance, x, secondIndent, topSpacing, bottomSpacing, method }
}
const fn code(x: f64, method: u32) -> Estilo { Estilo { courier: true, ..e(0.86, 0, 0.0, x, 0.5, 0.0, 0.0, method) } }
const CODE0: Estilo = code(0.0, 0);
/// None para EQUATION, PICTURE y SCRIPT, que van aparte.
pub fn estilo(t: T) -> Option<Estilo> {
    let quote = |x| e(0.86, 0, 0.0, x, 0.0, 0.1, 0.1, 0);
    Some(match t {
        T::INTRO | T::NORMAL => e(1.0, 0, 0.0, 0.03, 0.0, 0.1, 0.1, 0),
        T::ENTRY => e(1.4, BOLD, 0.5, 0.0, 0.0, 0.25 / 1.4, 0.1 / 1.4, HyperPage_USE_ENTRY_HINT),
        T::SUBHEADER => e(1.2, BOLD, 0.4, 0.0, 0.0, 0.25 / 1.2, 0.1 / 1.2, HyperPage_USE_ENTRY_HINT),
        T::LIST_ITEM => e(1.0, 0, 0.0, 0.30, 0.2, 0.0, 0.0, 0),
        T::LIST_ITEM1 => e(1.0, 0, 0.0, 0.57, 0.2, 0.0, 0.0, 0),
        T::LIST_ITEM2 => e(1.0, 0, 0.0, 0.84, 0.2, 0.0, 0.0, 0),
        T::LIST_ITEM3 => e(1.0, 0, 0.0, 1.11, 0.2, 0.0, 0.0, 0),
        T::TERM => e(1.0, 0, 0.2, 0.03, 0.0, 0.1, 0.03, 0),
        T::TERM1 => e(1.0, 0, 0.2, 0.50, 0.0, 0.05, 0.03, 0),
        T::TERM2 => e(1.0, 0, 0.2, 0.97, 0.0, 0.03, 0.03, 0),
        T::TERM3 => e(1.0, 0, 0.2, 1.44, 0.0, 0.03, 0.03, 0),
        T::DEFINITION => e(1.0, 0, 0.0, 0.5, 0.0, 0.03, 0.1, 0),
        T::DEFINITION1 => e(1.0, 0, 0.0, 0.97, 0.0, 0.03, 0.05, 0),
        T::DEFINITION2 => e(1.0, 0, 0.0, 1.44, 0.0, 0.03, 0.03, 0),
        T::DEFINITION3 => e(1.0, 0, 0.0, 1.93, 0.0, 0.03, 0.03, 0),
        T::CODE => code(0.3, HyperPage_EXECUTABLE),
        T::CODE1 => code(0.6, 0), T::CODE2 => code(0.9, 0), T::CODE3 => code(1.2, 0), T::CODE4 => code(1.5, 0), T::CODE5 => code(1.8, 0),
        T::CAPTION => e(0.86, 0, 0.0, 0.5, 0.5, 0.0, 0.2, 0),
        T::QUOTE => quote(0.5), T::QUOTE1 => quote(1.0), T::QUOTE2 => quote(1.5), T::QUOTE3 => quote(2.0),
        T::PROTOTYPE => e(1.0, 0, 0.0, 0.03, 0.5, 0.0, 0.0, 0),
        T::EQUATION | T::PICTURE | T::SCRIPT => return None,
    })
}

impl HyperPage {
    pub fn saveHistory(&mut self, title: Option<&str>) {
        let Some(title) = title else { return };
        // Se guarda encima de todo.
        while self.historyPointer < 19 && self.history[self.historyPointer].is_some() { self.historyPointer += 1 }
        let p = self.historyPointer;
        if let Some(h) = &self.history[p] { if h == title { return } } else if p > 0 && self.history[p - 1].as_deref() == Some(title) {
            self.historyPointer -= 1;
            return;
        }
        if p == 19 && self.history[19].is_some() { self.history.rotate_left(1) }
        self.history[p] = Some(title.into());
    }
    fn espacio(&self, topSpacing: f64, size: f64) -> f64 { (if self.previousBottomSpacing > topSpacing { self.previousBottomSpacing } else { topSpacing }) * size / 12.0 }
    pub fn HyperPage_initSheetOfPaper(&mut self, g: &mut dyn Graphics) {
        let Some(i) = self.impresion.clone() else { return };
        let reflect = i.mirror && i.d_printingPageNumber & 1 == 0;
        self.d_y = PAPER_TOP - TOP_MARGIN;
        self.d_x = 0.0;
        self.previousBottomSpacing = 0.0;
        g.setFont(Fuente::Times);
        g.setFontSize(12.0);
        g.setFontStyle(ITALIC);
        for (c, y, v) in [(&i.header, PAPER_TOP, Vertical::TOP), (&i.footer, i.paperBottom, Vertical::BOTTOM)] {
            let (izquierda, derecha) = if reflect { (&c.outside, &c.inside) } else { (&c.inside, &c.outside) };
            for (s, dx, h) in [(izquierda, 0.0, Horizontal::LEFT), (&c.middle, 3.0, Horizontal::CENTRE), (derecha, 6.0, Horizontal::RIGHT)] {
                g.setTextAlignment(h, v);
                g.text(0.7 + dx, y, s);
            }
        }
        g.setFontStyle(0);
        if i.d_printingPageNumber != 0 { g.text(0.7 + if reflect { 0.0 } else { 6.0 }, i.paperBottom, &i.d_printingPageNumber.to_string()); }
        g.setTextAlignment(Horizontal::LEFT, Vertical::BOTTOM);
    }
    fn otraHoja(&mut self, g: &mut dyn Graphics) {
        g.nextSheetOfPaper();
        if let Some(i) = &mut self.impresion { if i.d_printingPageNumber != 0 { i.d_printingPageNumber += 1 } }
        self.HyperPage_initSheetOfPaper(g);
    }
    pub fn HyperPage_any(&mut self, g: &mut dyn Graphics, text: &str, font: Fuente, size: f64, e: Estilo) {
        if self.rightMargin == 0.0 { return }
        let largo = text.chars().count();
        let heightGuess = size * (1.2 / 72.0) * ((size as i64 * largo as i64) / (self.rightMargin * 150.0) as i32 as i64) as f64;
        if let Some(i) = &self.impresion {
            let suelo = i.paperBottom + BOTTOM_MARGIN + e.minFooterDistance + size * (1.2 / 72.0) * (largo as f64 / (6.0 * 10.0));
            g.setFont(font);
            g.setFontSize(size);
            self.d_y -= if self.d_y == PAPER_TOP - TOP_MARGIN { 0.0 } else { self.espacio(e.topSpacing, size) };
            self.d_y -= size * (1.2 / 72.0);
            if self.d_y < suelo {
                self.otraHoja(g);
                g.setFont(font);
                g.setFontSize(size);
                self.d_y -= size * (1.2 / 72.0);
            }
            self.d_x = 0.7 + e.x;
            g.setWrapWidth(6.0 - e.x);
            g.setSecondIndent(e.secondIndent);
            g.setFontStyle(e.style);
            g.text(self.d_x, self.d_y, text);
            if e.method & HyperPage_ADD_BORDER != 0 {
                let y = self.d_y + size * (1.2 / 72.0) + 0.07;
                g.setLineWidth(3.0);
                g.line(0.7, y, 6.7, y);
                g.setLineWidth(1.0);
            }
            self.d_y = g.inqTextY();
        } else {
            if e.method & HyperPage_USE_ENTRY_HINT != 0 && self.entryHint.as_deref() == Some(text) { self.entryPosition = self.d_y }
            self.d_y -= self.espacio(e.topSpacing, size);
            self.d_y -= size * (1.2 / 72.0);
            self.d_x = e.x;
            if self.d_y < PAGE_HEIGHT - SCREEN_HEIGHT { self.d_y -= heightGuess } else {
                g.setFont(font);
                g.setFontSize(size);
                g.setWrapWidth(self.rightMargin - e.x - 0.1);
                g.setSecondIndent(e.secondIndent);
                g.setFontStyle(e.style);
                self.links.extend(g.text(self.d_x, self.d_y, text));
                if e.method & HyperPage_ADD_BORDER != 0 {
                    g.setLineWidth(2.0);
                    g.line(0.0, self.d_y, self.rightMargin, self.d_y);
                    g.setLineWidth(1.0);
                }
                self.d_y = g.inqTextY();
            }
        }
        self.previousBottomSpacing = e.bottomSpacing;
    }
    pub fn HyperPage_pageTitle(&mut self, g: &mut dyn Graphics, title: &str) {
        let arriba = if self.impresion.is_some() { 0.4 / 2.0 } else { 0.2 / 2.0 };
        self.HyperPage_any(g, title, self.font, self.fontSize * 2.0, e(2.0, 0, 2.0, 0.0, 0.0, arriba, 0.3 / 2.0, HyperPage_ADD_BORDER));
    }
    /// HyperPage_intro, HyperPage_entry, HyperPage_listItem… según el tipo.
    pub fn HyperPage_texto(&mut self, g: &mut dyn Graphics, t: T, text: &str) { if let Some(e) = estilo(t) { self.conEstilo(g, e, text) } }
    fn conEstilo(&mut self, g: &mut dyn Graphics, e: Estilo, text: &str) {
        self.HyperPage_any(g, text, if e.courier { Fuente::Courier } else { self.font }, self.fontSize * e.size, e);
    }
    /// La firma del pie de la página, con su raya.
    pub fn firma(&mut self, g: &mut dyn Graphics, signature: &str) {
        self.HyperPage_any(g, "", self.font, self.fontSize, e(1.0, 0, 0.0, 0.0, 0.0, 0.1, 0.1, HyperPage_ADD_BORDER));
        self.HyperPage_any(g, signature, self.font, self.fontSize, e(1.0, ITALIC, 0.0, 0.03, 0.0, 0.1, 0.0, 0));
    }
    pub fn HyperPage_formula(&mut self, g: &mut dyn Graphics, formula: &str) {
        let (font, size, imprime) = (self.font, self.fontSize, self.impresion.is_some());
        let prepara = |g: &mut dyn Graphics| { g.setFont(font); g.setFontStyle(0); g.setFontSize(size) };
        let pinta = |g: &mut dyn Graphics, x: f64, y: f64| {
            g.setWrapWidth(0.0);
            g.setTextAlignment(Horizontal::CENTRE, Vertical::BOTTOM);
            let l = g.text(x, y, formula);
            g.setTextAlignment(Horizontal::LEFT, Vertical::BOTTOM);
            l
        };
        if imprime { prepara(g) }
        self.d_y -= if imprime && self.d_y == PAPER_TOP - TOP_MARGIN { 0.0 } else { self.espacio(0.2, size) };
        self.d_y -= size * (1.2 / 72.0);
        if let Some(i) = &self.impresion {
            if self.d_y < i.paperBottom + BOTTOM_MARGIN {
                self.otraHoja(g);
                g.setFont(font);
                g.setFontSize(size);
                self.d_y -= size * (1.2 / 72.0);
            }
            pinta(g, 3.7, self.d_y);
        } else if !(self.d_y > PAGE_HEIGHT + 2.0 || self.d_y < PAGE_HEIGHT - SCREEN_HEIGHT) {
            prepara(g);
            pinta(g, 0.5 * self.rightMargin, self.d_y);   // como en Praat, los enlaces de una fórmula no se pueden pulsar
        }
        self.previousBottomSpacing = 0.2;
    }
    /// HyperPage_picture y la parte del dibujo de HyperPage_script.
    fn marco(&mut self, g: &mut dyn Graphics, par: &ManPage_Paragraph, size: f64) -> R<()> {
        let real = |x: f64| x * if x < 0.0 { -1.0 } else { size / 12.0 };
        let (ancho, alto, font, imprime) = (real(par.width), real(par.height), self.font, self.impresion.is_some());
        let prepara = |g: &mut dyn Graphics| { g.setFont(font); g.setFontStyle(0); g.setFontSize(size) };
        if imprime { prepara(g) }
        self.d_y -= if imprime && self.d_y == PAPER_TOP - TOP_MARGIN { 0.0 } else { self.espacio(0.1, size) };
        let fuera = !imprime && (self.d_y > PAGE_HEIGHT + alto || self.d_y < PAGE_HEIGHT - SCREEN_HEIGHT);
        self.d_y -= alto;
        self.d_x = if ancho > self.rightMargin { 0.0 } else { 0.5 * (self.rightMargin - ancho) };
        if let Some(i) = &self.impresion {
            if self.d_y < i.paperBottom + BOTTOM_MARGIN {
                self.otraHoja(g);
                g.setFont(font);
                g.setFontSize(size);
                self.d_y -= alto;
            }
            self.d_x = (3.7 - 0.5 * ancho).max(0.0);
        } else if !fuera { prepara(g) }
        if !fuera {
            g.setWrapWidth(0.0);
            let donde = [self.d_x, self.d_x + ancho, self.d_y, self.d_y + alto];
            if par.tipo == T::PICTURE { g.picture(par, donde)? } else { g.script(par, donde, imprime)? }
            g.setTextAlignment(Horizontal::LEFT, Vertical::BOTTOM);
        }
        self.previousBottomSpacing = 0.1;
        Ok(())
    }
    /// Aquí Praat quita los decimales al tamaño de la letra.
    pub fn HyperPage_picture(&mut self, g: &mut dyn Graphics, par: &ManPage_Paragraph) -> R<()> { self.marco(g, par, self.fontSize.trunc()) }
    pub fn HyperPage_script(&mut self, g: &mut dyn Graphics, par: &ManPage_Paragraph) -> R<()> {
        if let Some(info) = par.cacheInfo.as_deref().filter(|s| !s.is_empty()) {
            // Praat cambia el color en la pantalla, no en el papel.
            g.setColour(Color::Magenta);
            self.conEstilo(g, CODE0, "\\#{=>}");
            g.setColour(Color::Black);
            let mut b = String::new();
            for c in info.chars() {
                if !Melder_isEndOfLine(c as u32) { b.push(c); continue }
                if b.contains("**AN ERROR OCCURRED IN THIS CODE CHUNK:**") || b.contains("**ERROR** This code chunk was not run,") { g.setColour(Color::Red) }
                // Si hay un tabulador en la línea, la primera columna también se tabula.
                if b.contains('\t') { b.insert(0, '\t') }
                self.HyperPage_texto(g, T::CODE, &b);
                b.clear();
            }
            g.setColour(Color::Black);
        }
        self.marco(g, par, self.fontSize)
    }

    // Desplazamiento, en quintos de pulgada.
    /// Al empezar a dibujar la página en pantalla.
    pub fn empieza(&mut self, g: &mut dyn Graphics) {
        if self.entryHint.is_some() && self.entryPosition != 0.0 {
            self.entryHint = None;
            self.top = (5.0 * (PAGE_HEIGHT - self.entryPosition)).max(0.0);
        }
        self.d_y = PAGE_HEIGHT + self.top / 5.0;
        self.d_x = 0.0;
        self.previousBottomSpacing = 0.0;
        self.links.clear();
        g.clearWs();
    }
    pub fn pageUp(&mut self) { self.top = (self.top - 24.0).max(0.0) }
    pub fn pageDown(&mut self) { self.top = (self.top + 24.0).min(PAGE_HEIGHT * 5.0 - 25.0) }
    /// El enlace que hay en ese punto de la pantalla.
    pub fn enlaceEn(&self, x: f64, y: f64) -> Option<&HyperLink> { self.links.iter().find(|l| y > l.y2DC && y < l.y1DC && x > l.x1DC && x < l.x2DC) }
    pub fn HyperPage_setEntryHint(&mut self, hint: &str) { self.entryHint = Some(hint.into()) }
}
