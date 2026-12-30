// SPDX-License-Identifier: GPL-3.0-or-later
//! El manual de ../manual con las órdenes de aquí: ManPage_runAllChunksToCache (sys/ManPage.cpp), las órdenes de ayuda (melder/melder_help.cpp, sys/praat.cpp)
//! y las del menú Help (sys/praat_objectMenus.cpp). Copyright (C) 1992-2026 Paul Boersma.
use crate::{anfitrion::Ventana, dibujo::Dibujo, Tabla};
use praat_graficos::{Font, Picture};
use praat_interprete::{IntRef, Praat};
use praat_manual::{ayuda::{self, Ayuda}, ManPage::*, ManPages::*, ManPages_toHtml::*};
use praat_melder::{throw, Context, R};
pub use praat_objetos::manual::{ManPages_class, Paginas};
use praat_objetos::thing::Data;
use std::{cell::RefCell, collections::HashMap, path::Path, rc::Rc};

/// Ejecuta los trozos de guion de una página, con objetos, variables y dibujo propios.
pub struct Trozos {
    pub letra: (Font, f64),
    praat: Praat, ventana: Rc<Ventana>, interprete: Option<IntRef>,
    /// Anchura y altura del dibujo de cada párrafo de la página.
    medidas: Vec<(f64, f64)>,
    /// El dibujo que ha dejado cada trozo.
    pub dibujos: Rc<RefCell<HashMap<usize, Picture>>>,
}
impl Default for Trozos { fn default() -> Self { Self::new() } }
impl Trozos {
    pub fn new() -> Self {
        let ventana = Rc::new(Ventana::new());
        ventana.en_manual.set(true);
        let mut praat = Praat::new(ventana.clone());
        praat.sinAvisos = 1;
        Trozos { praat, ventana, letra: (Font::Times, 12.0), interprete: None, medidas: vec![], dibujos: Rc::default() }
    }
    /// Antes de ejecutar los trozos de esta página.
    pub fn pagina(&mut self, p: &ManPage) {
        self.medidas = p.paragraphs.iter().map(|x| (x.width, x.height)).collect();
        // El texto ya calculado evita ejecutar el guion otra vez. Conservar
        // también su dibujo al cambiar de página, de ventana o de destino.
        self.dibujos = p.cacheGraphics.get_or_init(|| {
            Rc::new(RefCell::new(HashMap::<usize, Picture>::new()))
        }).clone().downcast().expect("dibujos del manual");
    }
}
impl Interprete for Trozos {
    fn empieza(&mut self) {
        self.acaba();
        self.dibujos.borrow_mut().clear();
        self.interprete = self.praat.Interpreter_createFromEnvironment(None).ok();
    }
    fn runDown(&mut self, trozo: usize, programa: &str, siguen: bool, carpeta: Option<&Path>, info: &mut String) -> R<()> {
        let (w, h) = self.medidas.get(trozo).copied().filter(|x| x.0 != 0.0 && x.1 != 0.0).unwrap_or((6.0, 4.0));
        *self.ventana.dibujo.borrow_mut() = Dibujo { picture: Picture::delManualConLetra(w, h, self.letra.0, self.letra.1)? };
        self.praat.MelderInfo_open();
        let i = self.interprete.clone().expect("empieza");
        let texto: Vec<char> = programa.chars().collect();
        // ManPage.cpp desactiva el progreso mientras ejecuta cada trozo.
        // La caché se usa tanto en la ventana como para generar HTML.
        let r = praat_melder::progreso::sin_progreso(|| match carpeta {
            Some(f) => { let f = f.to_string_lossy().replace('/', "\\"); self.praat.en_carpeta(f.clone(), |p| { if !siguen { i.borrow_mut().workingDirectory = f } p.runDown_con(i, &texto, siguen) }) }
            None => self.praat.runDown_con(i, &texto, siguen),
        });
        *info += self.praat.Melder_getInfo();
        self.dibujos.borrow_mut().insert(trozo, std::mem::take(&mut *self.ventana.dibujo.borrow_mut()).picture);
        r
    }
    fn acaba(&mut self) { self.ventana.lista.borrow_mut().clear(); self.ventana.ultimo.set(0); }
}
/// Los PNG de los trozos y de las figuras (PICTURE).
pub struct Figuras<'a> { pub carpeta: &'a Path, pub dibujos: Rc<RefCell<HashMap<usize, Picture>>> }
impl Dibujante for Figuras<'_> {
    fn dibuja(&mut self, png: &str, resolucion: i32, trozo: usize, par: &ManPage_Paragraph) -> R<()> {
        let d = self.dibujos.borrow();
        let mut figura = None;
        if let Some(n) = &par.draw { let mut p = Picture::deFigura(par.width, par.height)?; crate::figuras::dibuja(n, &mut p.graphics)?; figura = Some(p) }
        let Some(p) = figura.as_ref().or(d.get(&trozo)) else { return throw(format!("El trozo de {png} no ha dibujado nada.")) };
        let b = p.delManual_png(resolucion, par.width, par.height)?;
        std::fs::write(self.carpeta.join(png), b).or_else(|_| throw(format!("Cannot create file “{}”.", self.carpeta.join(png).display())))
    }
}
/// ManPages_writeAllToHtmlDir con los trozos ejecutados aquí.
pub fn guarda_html(me: &mut ManPages, carpeta: &Path) -> R<()> {
    me.muele()?;
    let mut t = Trozos::new();
    for i in 0..me.pages.len() {
        t.pagina(&me.pages[i]);
        let mut f = Figuras { carpeta, dibujos: t.dibujos.clone() };
        let n = nombreHtml(&me.pages[i].title);
        let b = writePageAsHtml(me, Some(&mut t), Some(&mut f), &n, i)?;
        let a = carpeta.join(&n);
        if !igual(&a, &b) { escribe(&a, &b)? }
    }
    Ok(())
}
impl crate::clases::Clase for Paginas { 
    const NOMBRE: &'static str = "ManPages";
    fn de(x: &dyn Data) -> Option<&Self> { x.as_any().downcast_ref() }
    fn de_mut(x: &mut dyn Data) -> Option<&mut Self> { x.as_any_mut().downcast_mut() }
}
pub fn lee_paginas(f: &str) -> R<Box<dyn Data>> {
    let m = ManPages::lee(Path::new(f)).context(|| "ManPages not read.".into())?;
    Ok(Box::new(Paginas { paginas: Rc::new(RefCell::new(m)), ..Default::default() }))
}
/// Los títulos de «Go to manual page...», en su orden.
pub fn titulos() -> R<Vec<String>> { let mut m = manualDePraat()?; Ok(m.ManPages_getTitles()?.into_iter().map(String::from).collect()) }

pub fn apunta(t: &mut Tabla) {
    // Con --run, Praat no llega a poner su helpProc: se ven los mensajes de defaultHelp y defaultSearch, y el guion sigue.
    for (n, _) in ayuda::todas() {
        t.insert(n, |c| {
            match ayuda::de(&c.f.nombre) {
                Some(Ayuda::Pagina(x)) => eprintln!("Error: Don’t know how to find help on “{x}”.\n"),
                _ => eprintln!("Error: Do not know how to search.\n"),
            }
            Ok(())
        });
    }
    // Praat 7.0.04 se cierra en «Search Praat manual...» (Ui.cpp, línea 1872); aquí, el mensaje que da el cuerpo de la orden.
    for n in ["PRAAT__SearchManual", "PRAAT__GoToManualPage"] { t.insert(n, |_| throw("Cannot view a manual from batch.")); }
    // Praat 7.0.04 guarda aquí sin comprobar la confianza (sys/praat_objectMenus.cpp:619); se pide, como en la orden del manual entero.
    t.insert("PRAAT_ManPages_saveToHtmlFolder", |c| {
        let f = c.a.s("folder").to_string();
        let f = c.p.relativePathToFolder(&f)?;
        c.p.Melder_checkTrust(&format!("save the manual to the folder\n“{f}”"))?;
        for (o, _) in c.todos::<Paginas>() { let m = crate::contexto::ver::<Paginas>(&o).paginas.clone(); let r = guarda_html(&mut m.borrow_mut(), Path::new(&f)); r? }
        Ok(())
    });
    t.insert("HELP_SaveManualToHtmlFolder", |c| {
        let f = c.a.s("folder").to_string();
        let f = c.p.relativePathToFolder(&f)?;
        c.p.Melder_checkTrust(&format!("save the manual to the folder\n“{f}”"))?;
        guarda_html(&mut manualDePraat()?, Path::new(&f))
    });
}
