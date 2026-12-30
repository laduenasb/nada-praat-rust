// SPDX-License-Identifier: GPL-3.0-or-later
//! sys/Manual.cpp y la navegación de sys/HyperPage.cpp, sin la ventana. Copyright (C) 1996-2026 Paul Boersma.
use crate::{HyperPage::*, ManPage::{kManPage_type as T, *}, ManPages::*};
use praat_melder::{throw, Context, R};
use praat_numeros::kar::Melder_toLowerCase;

/// `v_goToPage`: lo que hay que hacer al seguir un enlace.
#[derive(Clone, Debug, PartialEq)]
pub enum Destino {
    /// La página ya está puesta.
    Pagina,
    /// «\FI»: grabar o escuchar este archivo de sonido (`Melder_recordFromFile`).
    Sonido(String),
    /// «\SC»: ejecutar este guion con sus argumentos en la carpeta del manual (`praat_executeScriptFromFileNameWithArguments`).
    Guion(String),
}
pub struct Manual {
    pub hyperPage: HyperPage,
    pub manPages: ManPages,
    /// Índice desde 0; None: la página de la búsqueda.
    pub visiblePageNumber: Option<usize>,
    pub matches: Vec<usize>,
    /// El título de la ventana, que es el del manual entero.
    pub windowTitle: String,
    pub suppressLinksHither: bool,
}

fn minusculas(s: &str) -> String { s.chars().map(|c| crate::kar(Melder_toLowerCase(c as u32))).collect() }
/// Puntos de una palabra (en minúsculas) en una página: 300 si está en el título, 10000 más si es el título entero,
/// 10 por cada párrafo que la tenga y 1 más si la tiene dos veces.
pub fn searchToken(page: &ManPage, token: &str) -> f64 {
    if token.is_empty() { return 1.0 }
    let mut goodness = 0.0;
    let titulo = minusculas(&page.title);
    if titulo.contains(token) { goodness += 300.0 }
    if titulo == token { goodness += 10000.0 }
    for t in page.paragraphs.iter().filter_map(|p| p.text.as_deref()) {
        let t = minusculas(t);
        if let Some(i) = t.find(token) {
            goodness += 10.0;
            if t[i + token.len()..].contains(token) { goodness += 1.0 }
        }
    }
    goodness
}
/// Las 20 páginas mejores, de más a menos puntos; a igualdad, por orden. Los puntos de las palabras se multiplican.
pub fn busca(me: &ManPages, query: &str) -> Vec<usize> {
    let q = minusculas(&query.replace('\n', " "));
    let mut v: Vec<(usize, f64)> = me.pages.iter().map(|p| q.split(' ').map(|t| searchToken(p, t)).product()).enumerate().filter(|x| x.1 > 0.0).collect();
    v.sort_by(|a, b| b.1.total_cmp(&a.1));
    v.into_iter().take(20).map(|x| x.0).collect()
}

impl Manual {
    /// Los trozos de guion de la página no se ejecutan aquí: antes de `v_draw`, llamar a `runAllChunksToCache`.
    pub fn Manual_create(openingPageTitle: &str, mut manPages: ManPages) -> R<Self> {
        let i = manPages.ManPages_lookUp(openingPageTitle)
            .and_then(|i| match i { Some(i) => Ok(i), None => throw(format!("Page “{openingPageTitle}” not found.")) })
            .context(|| "Manual window not created.".into())?;
        // Si el título de la primera página empieza por «-», es el del manual.
        let windowTitle = match manPages.pages[0].title.strip_prefix('-') {
            Some(t) => { let t: String = t.chars().take(100).collect(); t.strip_suffix('-').map(String::from).unwrap_or(t) }
            None => "Praat Manual".into(),
        };
        let mut hyperPage = HyperPage { optionalCurrentPageTitle: Some(openingPageTitle.into()), ..Default::default() };
        hyperPage.history[0] = Some(openingPageTitle.into());
        Ok(Self { hyperPage, manPages, visiblePageNumber: Some(i), matches: vec![], windowTitle, suppressLinksHither: false })
    }
    /// Ejecuta los trozos de la página visible. Si uno falla, su mensaje queda en `manPages.avisos`.
    pub fn runAllChunksToCache(&mut self, interprete: Option<&mut dyn Interprete>) -> R<()> {
        let Some(i) = self.visiblePageNumber else { return Ok(()) };
        let carpeta = self.manPages.rootDirectory.clone();
        let carpeta = (!carpeta.as_os_str().is_empty()).then_some(&*carpeta);
        if let Some(aviso) = ManPage_runAllChunksToCache(&mut self.manPages.pages[i], interprete, carpeta)? { self.manPages.avisos.push(aviso) }
        Ok(())
    }
    pub fn v_draw(&mut self, g: &mut dyn Graphics) -> R<()> {
        let h = &mut self.hyperPage;
        let Some(i) = self.visiblePageNumber else {
            h.HyperPage_pageTitle(g, "Best matches");
            h.HyperPage_texto(g, T::INTRO, "The best matches to your query seem to be:");
            for &m in &self.matches { h.HyperPage_texto(g, T::LIST_ITEM, &format!("• @@{}", self.manPages.pages[m].title)) }
            return Ok(());
        };
        let page = &self.manPages.pages[i];
        h.HyperPage_pageTitle(g, &page.title);
        for par in &page.paragraphs {
            match par.tipo {
                T::PICTURE => h.HyperPage_picture(g, par)?,
                T::SCRIPT => h.HyperPage_script(g, par)?,
                T::EQUATION => h.HyperPage_formula(g, par.text.as_deref().unwrap_or("")),
                t => h.HyperPage_texto(g, t, par.text.as_deref().unwrap_or("")),
            }
        }
        let imprime = h.impresion.is_some();
        if self.manPages.ManPages_uniqueLinksHither(i) > 0 {
            let mut goAhead = true;
            if page.paragraphs.last().is_some_and(|p| !p.text.as_deref().unwrap_or("").ends_with(':')) {
                if imprime && self.suppressLinksHither { goAhead = false } else { h.HyperPage_texto(g, T::ENTRY, "Links to this page") }
            }
            if goAhead {
                for l in page.linksHither.iter().filter(|l| !page.linksThither.contains(l)) { h.HyperPage_texto(g, T::LIST_ITEM, &format!("@@{}@", self.manPages.pages[*l].title)) }
            }
        }
        if !imprime { h.firma(g, &page.signature) }
        Ok(())
    }
    /// Imprime las páginas cuyo título empieza por `principio`. Los datos de la hoja están en `hyperPage.impresion`.
    pub fn print(&mut self, g: &mut dyn Graphics, principio: &str, mut interprete: Option<&mut dyn Interprete>) -> R<()> {
        let antes = self.visiblePageNumber;
        self.hyperPage.HyperPage_initSheetOfPaper(g);
        for i in 0..self.manPages.pages.len() {
            if self.manPages.pages[i].title.starts_with(principio) {
                self.v_goToPage_number(i as i64 + 1)?;
                self.runAllChunksToCache(interprete.as_mut().map(|x| &mut **x as &mut dyn Interprete))?;
                self.v_draw(g)?;
                self.v_goToPage_number(antes.map_or(0, |x| x as i64 + 1))?;
            }
        }
        self.hyperPage.impresion = None;
        Ok(())
    }

    // Navegación. Los números de página van desde 1 y el 0 es la búsqueda, como en Praat.
    pub fn v_getNumberOfPages(&self) -> i64 { self.manPages.pages.len() as i64 }
    pub fn v_getCurrentPageNumber(&self) -> i64 { self.visiblePageNumber.map_or(1, |i| i as i64 + 1) }
    pub fn v_goToPage_number(&mut self, n: i64) -> R<()> {
        if n < 0 || n > self.v_getNumberOfPages() { return throw(format!("Page {n} not found.")) }
        self.visiblePageNumber = (n as usize).checked_sub(1);
        self.hyperPage.optionalCurrentPageTitle = self.visiblePageNumber.map(|i| self.manPages.pages[i].title.clone());
        if n > 0 { self.manPages.invalidateCache() }
        Ok(())
    }
    pub fn v_goToPage(&mut self, title: Option<&str>) -> R<Destino> {
        let Some(title) = title else { self.v_goToPage_number(0)?; return Ok(Destino::Pagina) };
        if let Some(s) = title.strip_prefix("\\FI") { return Ok(Destino::Sonido(MelderFolder_relativePathToFile(&self.manPages.rootDirectory, s))) }
        if let Some(s) = title.strip_prefix("\\SC") { return Ok(Destino::Guion(s.into())) }
        match self.manPages.ManPages_lookUp(title)? {
            Some(i) => self.v_goToPage_number(i as i64 + 1).map(|_| Destino::Pagina),
            None if title.starts_with('`') => throw(format!("Page {title} not found.")),
            None => throw(format!("Page “{title}” not found.")),
        }
    }
    pub fn HyperPage_goToPage(&mut self, pageTitle: &str) -> R<Destino> {
        let d = self.v_goToPage(Some(pageTitle))?;
        if d == Destino::Pagina {
            self.hyperPage.saveHistory(Some(pageTitle));
            self.hyperPage.optionalCurrentPageTitle = Some(pageTitle.into());
            self.hyperPage.top = 0.0;
        }
        Ok(d)
    }
    pub fn HyperPage_goToPage_number(&mut self, n: i64) -> R<()> { self.v_goToPage_number(n)?; self.hyperPage.top = 0.0; Ok(()) }
    /// Pulsar un enlace: antes de irse, se guarda la página en la que se está.
    pub fn pulsa(&mut self, x: f64, y: f64) -> R<Option<Destino>> {
        let Some(l) = self.hyperPage.enlaceEn(x, y).map(|l| l.name.clone()) else { return Ok(None) };
        let actual = self.hyperPage.optionalCurrentPageTitle.clone();
        self.hyperPage.saveHistory(actual.as_deref());
        self.HyperPage_goToPage(&l).map(Some)
    }
    fn historia(&mut self, p: usize) -> R<()> {
        self.hyperPage.historyPointer = p;
        let t = self.hyperPage.history[p].clone();
        if !matches!(self.v_goToPage(t.as_deref())?, Destino::Guion(_)) { self.hyperPage.top = 0.0 }   // Praat no guarda por dónde iba
        Ok(())
    }
    pub fn do_back(&mut self) -> R<()> { match self.hyperPage.historyPointer { 0 => Ok(()), p => self.historia(p - 1) } }
    pub fn do_forth(&mut self) -> R<()> {
        let p = self.hyperPage.historyPointer;
        if p >= 19 || self.hyperPage.history[p + 1].is_none() { Ok(()) } else { self.historia(p + 1) }
    }
    pub fn previousPage(&mut self) -> R<()> { let n = self.v_getCurrentPageNumber(); self.HyperPage_goToPage_number(if n > 1 { n - 1 } else { self.v_getNumberOfPages() }) }
    pub fn nextPage(&mut self) -> R<()> { let n = self.v_getCurrentPageNumber(); self.HyperPage_goToPage_number(if n < self.v_getNumberOfPages() { n + 1 } else { 1 }) }
    /// «Home»: la página «Intro» o, si no está, la primera.
    pub fn home(&mut self) -> R<()> { let i = self.manPages.ManPages_lookUp("Intro")?; self.HyperPage_goToPage_number(i.map_or(1, |i| i as i64 + 1)) }
    pub fn Manual_search(&mut self, query: &str) -> R<()> { self.matches = busca(&self.manPages, query); self.HyperPage_goToPage_number(0) }
    /// El nombre que propone «Save page as HTML file...».
    pub fn nombreParaGuardar(&self) -> Option<String> {
        self.visiblePageNumber.map(|i| self.manPages.pages[i].title.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect::<String>() + ".html")
    }
}
