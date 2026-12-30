// SPDX-License-Identifier: GPL-3.0-or-later
use praat_algoritmos::{
    dwtools::GaussianMixture::{
        covs, GaussianMixture_TableOfReal_improveLikelihood, GaussianMixture_TableOfReal_to_GaussianMixture_CEMM,
        TableOfReal_to_GaussianMixture,
    },
    stat::TableOfReal_create,
};
use praat_melder::{progreso, throw, R};
use praat_objetos::{clases::CrossCorrelationTableList, enums::{kGaussianMixtureCriterion, kGaussianMixtureStorage}};
use praat_ordenes::dw::{CrossCorrelationTable_create, Diagonalizer_create, Diagonalizer_CrossCorrelationTableList_improveDiagonality};
use std::cell::{Cell, RefCell};

thread_local! {
    static AVISOS: RefCell<Vec<(f64, String)>> = const { RefCell::new(Vec::new()) };
    static CANCELA: Cell<Option<f64>> = const { Cell::new(None) };
}

fn recibe(fraccion: f64, texto: &str) -> R<()> {
    AVISOS.with_borrow_mut(|avisos| avisos.push((fraccion, texto.into())));
    if CANCELA.get() == Some(fraccion) { return throw("Interrupted!"); }
    Ok(())
}

#[test]
fn diagonalizacion_conserva_resultado_parcial_al_interrumpir() {
    let mut lista = CrossCorrelationTableList::default();
    for valores in [[3.0, 0.5, 0.5, 2.0], [1.0, 0.25, 0.25, 4.0]] {
        let mut tabla = CrossCorrelationTable_create(2).unwrap();
        tabla.data.cells.copy_from_slice(&valores);
        lista.items.push(Box::new(tabla));
    }
    progreso::instala(Some(recibe));
    for (metodo, fraccion, texto, contexto) in [
        (1, 1.0 / 5.0, "Iteration: 1, norm: ", "qdiag"),
        (2, 1.0 / 4.0, "Iteration: 1, measure: ", "ffdiag"),
    ] {
        let mut esperado = Diagonalizer_create(2).unwrap();
        progreso::sin_progreso(|| {
            Diagonalizer_CrossCorrelationTableList_improveDiagonality(&mut esperado, &lista, 1, 0.0, metodo)
        }).unwrap();
        assert!(AVISOS.take().is_empty());

        let mut parcial = Diagonalizer_create(2).unwrap();
        CANCELA.set(Some(fraccion));
        Diagonalizer_CrossCorrelationTableList_improveDiagonality(&mut parcial, &lista, 4, 0.0, metodo).unwrap();
        assert_eq!(parcial.data.cells, esperado.data.cells);
        let avisos = AVISOS.take();
        assert_eq!(avisos.len(), 3);
        assert_eq!(avisos[0], (0.0, "Simultaneous diagonalization of many CrossCorrelationTables...".into()));
        assert_eq!(avisos[1].0, fraccion);
        assert!(avisos[1].1.starts_with(texto));
        assert_eq!(avisos[2], (1.0, String::new()));

        CANCELA.set(Some(0.0));
        let error = Diagonalizer_CrossCorrelationTableList_improveDiagonality(
            &mut Diagonalizer_create(2).unwrap(), &lista, 4, 0.0, metodo,
        ).unwrap_err();
        assert!(error.0.contains("Interrupted!"));
        assert!(error.0.contains(contexto));
        assert_eq!(AVISOS.take().len(), 1);
        CANCELA.set(None);
    }
    progreso::instala(None);
}

#[test]
fn mezcla_gaussiana_anuncia_el_ajuste_y_conserva_la_iteracion_completada() {
    let mut tabla = TableOfReal_create(6, 1).unwrap();
    tabla.data.cells.copy_from_slice(&[-3.0, -1.0, -0.5, 0.5, 1.0, 3.0]);
    let criterio = kGaussianMixtureCriterion::LIKELIHOOD;
    let inicial = TableOfReal_to_GaussianMixture(
        &tabla, 1, 0.0, 0, 0.0, kGaussianMixtureStorage::DIAGONALS, criterio,
    ).unwrap();
    let (mut esperado, mut parcial) = (inicial.clone(), inicial.clone());
    progreso::instala(Some(recibe));
    progreso::sin_progreso(|| {
        GaussianMixture_TableOfReal_improveLikelihood(&mut esperado, &tabla, 0.0, 1, 0.0, criterio)
    }).unwrap();
    assert!(AVISOS.take().is_empty());
    CANCELA.set(Some(0.25));
    GaussianMixture_TableOfReal_improveLikelihood(&mut parcial, &tabla, 0.0, 4, 0.0, criterio).unwrap();
    assert_eq!(parcial.mixingProbabilities, esperado.mixingProbabilities);
    let (cov_parcial, cov_esperada) = (covs(&parcial)[0], covs(&esperado)[0]);
    assert_eq!(cov_parcial.centroid, cov_esperada.centroid);
    assert_eq!(cov_parcial.data.cells, cov_esperada.data.cells);
    let avisos = AVISOS.take();
    assert_eq!(avisos.len(), 3);
    assert_eq!(avisos[0], (0.0, "Improve likelihood...".into()));
    assert_eq!(avisos[1].0, 0.25);
    assert!(avisos[1].1.starts_with("(1/n)*Likelihood: "));
    assert!(avisos[1].1.contains(", L0: "));
    assert_eq!(avisos[2], (1.0, String::new()));

    CANCELA.set(Some(0.0));
    let error = GaussianMixture_TableOfReal_improveLikelihood(&mut parcial, &tabla, 0.0, 4, 0.0, criterio)
        .unwrap_err();
    assert!(error.0.contains("Interrupted!"));
    assert!(error.0.contains("likelihood cannot be improved."));
    assert_eq!(AVISOS.take(), [(0.0, "Improve likelihood...".into())]);

    CANCELA.set(None);
    // Con el mínimo superior al número de componentes se evita el bucle CEMM.
    GaussianMixture_TableOfReal_to_GaussianMixture_CEMM(&inicial, &tabla, 2, 4, 0.0).unwrap();
    assert_eq!(AVISOS.take(), [(0.0, "Gaussian mixture...".into()), (1.0, String::new())]);
    progreso::instala(None);
}
