// SPDX-License-Identifier: GPL-3.0-or-later
use praat_graficos::{Font, Picture};
use praat_manual::ManPage::{kManPage_type, ManPage, ManPage_Paragraph, ManPage_runAllChunksToCache};
use praat_ordenes::manual::Trozos;
use std::rc::Rc;

#[test]
fn la_segunda_ventana_recupera_el_dibujo_sin_repetir_el_guion() {
    let mut par = ManPage_Paragraph::new(kManPage_type::SCRIPT,
        "Draw line: 0, 0, 1, 1\nwriteInfoLine: 123\n".into());
    par.width = 4.0;
    par.height = 2.0;
    let mut pagina = ManPage { paragraphs: vec![par], ..Default::default() };
    let mut t = Trozos::new();
    t.pagina(&pagina);
    let aviso = ManPage_runAllChunksToCache(&mut pagina, Some(&mut t), None).unwrap();
    assert_eq!(aviso, None);
    let anterior = t.dibujos.clone();
    assert!(anterior.borrow().contains_key(&0));
    t.pagina(&ManPage::default());
    assert!(t.dibujos.borrow().is_empty());
    let mut otra = Trozos::new();
    otra.pagina(&pagina);
    assert!(Rc::ptr_eq(&anterior, &otra.dibujos));
    // Sin intérprete fallaría si tratase de ejecutar el código de nuevo.
    ManPage_runAllChunksToCache(&mut pagina, None, None).unwrap();
    assert_eq!(pagina.paragraphs[0].cacheInfo.as_ref().unwrap().trim(), "123");
    pagina.invalidateCache();
    otra.pagina(&pagina);
    assert!(pagina.paragraphs[0].cacheInfo.is_none());
    assert!(otra.dibujos.borrow().is_empty());
    assert!(anterior.borrow().contains_key(&0));
}

fn dimensiones(w: f64, h: f64, tamano: f64) -> [i64; 2] {
    let g = Picture::delManualConLetra(w, h, Font::Helvetica, tamano).unwrap().graphics;
    assert_eq!(g.Graphics_inqFont(), Font::Helvetica);
    assert_eq!(g.Graphics_inqFontSize(), tamano);
    assert_eq!(g.Graphics_inqWsWindow(), [0.0, w, 0.0, h]);
    let [x1, x2, y1, y2] = g.Graphics_inqWsViewport();
    [(x2 - x1).abs(), (y2 - y1).abs()]
}

#[test]
fn solo_las_dimensiones_positivas_siguen_el_tamano_de_letra() {
    let [w, h] = dimensiones(4.0, 2.0, 12.0);
    assert_eq!([w, h], [400, 200]);
    assert_eq!(dimensiones(4.0, 2.0, 24.0), [2*w, 2*h]);
    assert_eq!(dimensiones(-4.0, 2.0, 24.0), [w, 2*h]);
    assert_eq!(dimensiones(4.0, -2.0, 24.0), [2*w, h]);
}

#[test]
fn html_conserva_times_de_doce_puntos() {
    let g = Picture::delManual(4.0, 2.0).unwrap().graphics;
    assert_eq!(g.Graphics_inqFont(), Font::Times);
    assert_eq!(g.Graphics_inqFontSize(), 12.0);
    let normal = Picture::delManualConLetra(4.0, 2.0, Font::Times, 12.0).unwrap();
    assert_eq!(g.Graphics_inqWsViewport(), normal.graphics.Graphics_inqWsViewport());
}
