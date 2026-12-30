// SPDX-License-Identifier: GPL-3.0-or-later
//! Pruebas sin Praat: la navegación y la colocación no se pueden pedir por Info, así que aquí solo se siguen las reglas leídas en la fuente.
use praat_manual::{ayuda, HyperPage::*, ManPage::*, ManPages::*, Manual::*};
/// Cada texto ocupa una línea; el enlace, un cuadro de 1 × 1 en su sitio.
#[derive(Default)]
struct Papel { y: f64, textos: Vec<(f64, f64, String)>, dibujos: Vec<[f64; 4]> }
impl Graphics for Papel {
    fn setFont(&mut self, _: Fuente) {} fn setFontSize(&mut self, _: f64) {} fn setFontStyle(&mut self, _: i32) {} fn setWrapWidth(&mut self, _: f64) {}
    fn setSecondIndent(&mut self, _: f64) {} fn setTextAlignment(&mut self, _: Horizontal, _: Vertical) {} fn setColour(&mut self, _: Color) {}
    fn setLineWidth(&mut self, _: f64) {} fn line(&mut self, _: f64, _: f64, _: f64, _: f64) {} fn clearWs(&mut self) {} fn nextSheetOfPaper(&mut self) {}
    fn text(&mut self, x: f64, y: f64, t: &str) -> Vec<HyperLink> {
        self.y = y; self.textos.push((x, y, t.into()));
        t.strip_prefix("@@").map(|n| HyperLink { name: n.trim_end_matches('@').into(), x1DC: x, x2DC: x + 1.0, y1DC: -y + 0.05, y2DC: -y - 0.05 }).into_iter().collect()
    }
    fn inqTextY(&self) -> f64 { self.y }
    fn picture(&mut self, _: &ManPage_Paragraph, d: [f64; 4]) -> praat_melder::R<()> { self.dibujos.push(d); Ok(()) }
    fn script(&mut self, _: &ManPage_Paragraph, d: [f64; 4], _: bool) -> praat_melder::R<()> { self.dibujos.push(d); Ok(()) }
}
#[test] fn navega() {
    let mut m = Manual::Manual_create("Intro", manualDePraat().unwrap()).ok().unwrap();
    assert_eq!(m.windowTitle, "Praat Manual");
    assert_eq!(m.manPages.info.len(), 0);
    let mut p = Papel::default();
    m.hyperPage.rightMargin = 7.0;
    m.hyperPage.empieza(&mut p);
    m.v_draw(&mut p).unwrap();
    assert_eq!(p.textos[0].2, "Intro");
    let l = m.hyperPage.links[0].clone();
    m.pulsa(l.x1DC + 0.5, l.y2DC + 0.05).unwrap().unwrap();
    assert_eq!(m.hyperPage.optionalCurrentPageTitle.as_deref(), Some(&*l.name));
    m.do_back().unwrap();
    assert_eq!(m.hyperPage.optionalCurrentPageTitle.as_deref(), Some("Intro"));
    m.do_forth().unwrap();
    assert_eq!(m.hyperPage.optionalCurrentPageTitle.as_deref(), Some(&*l.name));
    let n = m.v_getNumberOfPages();
    m.HyperPage_goToPage_number(n).unwrap(); m.nextPage().unwrap(); assert_eq!(m.v_getCurrentPageNumber(), 1);
    m.previousPage().unwrap(); assert_eq!(m.v_getCurrentPageNumber(), n);
    assert_eq!(m.v_goToPage_number(n + 1).unwrap_err().0, format!("Page {} not found.", n + 1));
    assert_eq!(m.HyperPage_goToPage("nada de nada").unwrap_err().0, "Page “nada de nada” not found.");
    m.Manual_search("Pitch").unwrap();
    assert_eq!(m.visiblePageNumber, None);
    assert_eq!((m.matches.len(), &*m.manPages.pages[m.matches[0]].title), (20, "Pitch"));
    for i in 0..30 { m.HyperPage_goToPage(["Sound", "Pitch"][i % 2]).unwrap() ; }
    assert_eq!(m.hyperPage.historyPointer, 19);
}
#[test] fn ayudas() {
    assert_eq!(ayuda::de("HELP__AffineTransform_help"), Some(ayuda::Ayuda::Pagina("AffineTransform")));
    assert_eq!(ayuda::de("HELP_SearchManual_Fon"), Some(ayuda::Ayuda::Busqueda));
    let mut m = manualDePraat().unwrap();
    // Praat 7.0.04 enlaza siete páginas que no existen.
    let mut sin: Vec<&str> = ayuda::todas().filter(|x| !x.1.is_empty() && m.ManPages_lookUp(x.1).unwrap().is_none()).map(|x| x.1).collect();
    sin.sort();
    assert_eq!(sin, ["ComplexSpectrogram_help", "Diagonalizer", "ERPTier", "IntervalTier", "LineSpectralFrequencies", "TextTier", "Transition"]);
}
#[test] fn sin_interprete() {
    let mut m = manualDePraat().unwrap();
    let i = m.ManPages_lookUp("`abs`").unwrap().unwrap();
    assert!(praat_manual::ManPages_toHtml::writePageAsHtml(&mut m, None, None, "a.html", i).is_err());
}
