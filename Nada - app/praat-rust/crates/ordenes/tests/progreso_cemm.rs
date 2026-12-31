// SPDX-License-Identifier: GPL-3.0-or-later
use praat_algoritmos::{
    dwtools::GaussianMixture::TableOfReal_to_GaussianMixture,
    stat::TableOfReal_create,
};
use praat_interprete::{anfitrion::Anfitrion, Praat};
use praat_melder::{progreso, throw, R};
use praat_objetos::enums::{kGaussianMixtureCriterion, kGaussianMixtureStorage};
use praat_ordenes::anfitrion::Ventana;
use std::{cell::{Cell, RefCell}, rc::Rc};

thread_local! {
    static AVISOS: RefCell<Vec<(f64, String)>> = const { RefCell::new(Vec::new()) };
    static CANCELA: Cell<bool> = const { Cell::new(false) };
}

fn recibe(fraccion: f64, texto: &str) -> R<()> {
    AVISOS.with_borrow_mut(|avisos| avisos.push((fraccion, texto.into())));
    if fraccion == 0.0 && CANCELA.get() { return throw("Interrupted!") }
    Ok(())
}

#[test]
fn la_orden_con_modelo_anuncia_el_progreso_y_anexa_el_informe() {
    let ventana = Rc::new(Ventana::new());
    let mut praat = Praat::new(ventana.clone());
    let mut datos = TableOfReal_create(6, 1).unwrap();
    datos.data.cells.copy_from_slice(&[-3.0, -1.0, -0.5, 0.5, 1.0, 3.0]);
    let modelo = TableOfReal_to_GaussianMixture(
        &datos, 1, 0.0, 0, 0.0, kGaussianMixtureStorage::DIAGONALS,
        kGaussianMixtureCriterion::LIKELIHOOD,
    ).unwrap();
    ventana.nuevo(Box::new(modelo), None, "modelo").unwrap();
    ventana.nuevo(Box::new(datos), None, "datos").unwrap();
    for objeto in ventana.objetos() { ventana.selecciona(objeto.id, true) }
    praat.MelderInfo_write("Informe previo\n");
    let orden = "To GaussianMixture (CEMM): 1, 0.001, 1, \"yes\"\n";

    progreso::instala(Some(recibe));
    CANCELA.set(true);
    let error = praat.praat_executeScriptFromText(orden).unwrap_err();
    assert!(error.0.contains("Interrupted!\nGaussianMixture not improved."));
    assert_eq!(ventana.objetos().len(), 2);
    assert_eq!(praat.Melder_getInfo(), "Informe previo\n");
    assert_eq!(AVISOS.take(), [(0.0, String::from("Gaussian mixture..."))]);

    CANCELA.set(false);
    praat.praat_executeScriptFromText(orden).unwrap();
    progreso::instala(None);
    assert_eq!(ventana.objetos().len(), 3);
    let lineas: Vec<_> = praat.Melder_getInfo().lines().collect();
    assert_eq!(lineas.len(), 3);
    assert_eq!(lineas[0], "Informe previo");
    assert!(lineas[1].starts_with("iter = 0, ML = "));
    assert!(lineas[1].ends_with(" (1/n)*Messagelength"));
    assert!(lineas[2].starts_with("iter = 1, ML = "));
    // CEMM no actualiza la fracción en las iteraciones de la fuente.
    assert_eq!(AVISOS.take(), [(0.0, String::from("Gaussian mixture...")), (1.0, String::new())]);
}

#[test]
fn la_orden_desde_tabla_avisa_aunque_no_se_pida_el_informe() {
    let ventana = Rc::new(Ventana::new());
    let mut praat = Praat::new(ventana.clone());
    let mut datos = TableOfReal_create(6, 1).unwrap();
    datos.data.cells.copy_from_slice(&[-3.0, -1.0, -0.5, 0.5, 1.0, 3.0]);
    ventana.nuevo(Box::new(datos), None, "datos").unwrap();
    ventana.selecciona(ventana.objetos()[0].id, true);

    progreso::instala(Some(recibe));
    let resultado = praat.praat_executeScriptFromText("To GaussianMixture (CEMM): 1, 1, \"Diagonals\", 1, 0.001, \"no\"\n");
    progreso::instala(None);
    resultado.unwrap();
    assert_eq!(ventana.objetos().len(), 2);
    assert!(praat.Melder_getInfo().is_empty());
    assert_eq!(AVISOS.take(), [(0.0, String::from("Gaussian mixture...")), (1.0, String::new())]);
}
