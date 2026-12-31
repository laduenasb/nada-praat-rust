// SPDX-License-Identifier: GPL-3.0-or-later
use praat_algoritmos::dwtools::{
    Configuration::Configuration_create, Distance::Distance_create,
    MDS::Salience_create, Proximity::Dissimilarity_create,
};
use praat_interprete::{anfitrion::Anfitrion, Praat};
use praat_melder::{progreso, throw, R};
use praat_ordenes::{anfitrion::Ventana, dw::DistanceList_Configuration_Salience_indscal};
use std::{cell::{Cell, RefCell}, rc::Rc};

thread_local! {
    static AVISOS: RefCell<Vec<(f64, String)>> = const { RefCell::new(Vec::new()) };
    static CANCELA: Cell<bool> = const { Cell::new(false) };
}

fn recibe(fraccion: f64, texto: &str) -> R<()> {
    AVISOS.with_borrow_mut(|avisos| avisos.push((fraccion, texto.to_owned())));
    if CANCELA.get() && fraccion > 0.0 && fraccion < 1.0 {
        return throw("Interrupted!");
    }
    Ok(())
}

const DISTANCIAS: [f64; 16] = [
    0.0, 2.0, 3.0, 4.0,
    2.0, 0.0, 4.0, 3.0,
    3.0, 4.0, 0.0, 2.0,
    4.0, 3.0, 2.0, 0.0,
];

#[test]
fn smacof_anuncia_iteraciones_o_repeticiones_y_no_publica_al_cancelar() {
    let ventana = Rc::new(Ventana::new());
    let mut praat = Praat::new(ventana.clone());
    let mut disimilitud = Dissimilarity_create(4).unwrap();
    disimilitud.data.cells.copy_from_slice(&DISTANCIAS);
    let mut configuracion = Configuration_create(4, 1).unwrap();
    configuracion.data.cells.copy_from_slice(&[-2.0, -0.5, 0.5, 2.0]);
    ventana.nuevo(Box::new(disimilitud), None, "entrada").unwrap();
    ventana.nuevo(Box::new(configuracion), None, "inicio").unwrap();

    let seleccion = "selectObject: \"Dissimilarity entrada\"\nplusObject: \"Configuration inicio\"\n";
    let cierre = (1.0, String::new());
    progreso::instala(Some(recibe));
    for (repeticiones, titulo) in [(1, "MDS analysis"), (3, "MDS many times")] {
        let orden = format!("To Configuration (absolute mds): 0, 4, {repeticiones}\n");
        let objetos = ventana.objetos().len();
        CANCELA.set(true);
        let error = praat.praat_executeScriptFromText(&format!("{seleccion}{orden}")).unwrap_err();
        assert!(error.0.contains("Interrupted!"));
        assert!(error.0.contains("absolute mds method"));
        assert_eq!(ventana.objetos().len(), objetos);
        let avisos = AVISOS.take();
        assert_eq!(avisos.len(), 3);
        assert_eq!(avisos[0], (0.0, titulo.into()));
        if repeticiones == 1 {
            assert_eq!(avisos[1].0, 0.2);
            assert!(avisos[1].1.starts_with("kruskal: stress "));
        } else {
            assert_eq!(avisos[1], (0.25, "1 from 3".into()));
        }
        assert_eq!(avisos[2], cierre);

        praat.praat_executeScriptFromText(&format!("{seleccion}noprogress {orden}")).unwrap();
        assert_eq!(ventana.objetos().len(), objetos + 1);
        assert!(AVISOS.take().is_empty());
    }
    CANCELA.set(false);
    progreso::instala(None);
}

#[test]
fn indscal_cierra_al_cancelar_una_iteracion_y_silencia_los_avisos_por_opcion() {
    let mut distancia = Distance_create(4).unwrap();
    distancia.data.cells.copy_from_slice(&DISTANCIAS);
    let mut inicio = Configuration_create(4, 1).unwrap();
    inicio.data.cells.copy_from_slice(&[-2.0, -0.7, 0.6, 2.1]);
    let pesos = Salience_create(1, 1).unwrap();
    let calcula = |informa| {
        DistanceList_Configuration_Salience_indscal(&[&distancia], &inicio, &pesos, false, 0.0, 4, informa)
    };

    progreso::instala(Some(recibe));
    CANCELA.set(true);
    assert!(calcula(false).is_ok());
    assert!(AVISOS.take().is_empty());
    let error = calcula(true).unwrap_err();
    assert!(error.0.contains("Interrupted!"));
    assert!(error.0.contains("No indscal configuration calculated."));
    let avisos = AVISOS.take();
    assert_eq!(avisos.len(), 3);
    assert_eq!(avisos[0], (0.0, "INDSCAL analysis".into()));
    assert_eq!(avisos[1].0, 0.2);
    assert!(avisos[1].1.starts_with("indscal: varianceAccountedFor "));
    assert_eq!(avisos[2], (1.0, String::new()));

    CANCELA.set(false);
    assert!(calcula(true).is_ok());
    let avisos = AVISOS.take();
    assert_eq!(avisos.first().unwrap().1, "INDSCAL analysis");
    assert_eq!(avisos.last().unwrap(), &(1.0, String::new()));
    progreso::instala(None);
}
