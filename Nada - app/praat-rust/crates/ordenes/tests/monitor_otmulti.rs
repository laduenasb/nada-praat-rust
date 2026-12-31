// SPDX-License-Identifier: GPL-3.0-or-later
use praat_algoritmos::gram::{
    OTGrammar::{instala_dibujo_rankings, PairDistribution_add},
    OTMulti::OTMulti_PairDistribution_learn,
};
use praat_melder::{progreso, throw, R};
use praat_objetos::{
    clases::{OTCandidate, OTConstraint, OTMulti, PairDistribution},
    enums::{kOTGrammar_decisionStrategy as Estrategia, kOTGrammar_rerankingStrategy as Regla},
};
use std::cell::RefCell;

#[derive(Debug, PartialEq)]
struct Fotograma {
    dato: i64,
    total: i64,
    altura: f64,
    limites: (f64, f64),
    divisor: f64,
    rankings: Vec<f64>,
}

thread_local! {
    static AVISOS: RefCell<Vec<(f64, String)>> = const { RefCell::new(Vec::new()) };
    static FOTOGRAMAS: RefCell<Vec<Fotograma>> = const { RefCell::new(Vec::new()) };
}

fn registra_fotograma(dato: i64, total: i64, altura: f64, limites: (f64, f64), divisor: f64, rankings: &[f64]) {
    FOTOGRAMAS.with_borrow_mut(|fotogramas| fotogramas.push(Fotograma {
        dato, total, altura, limites, divisor, rankings: rankings.to_vec(),
    }));
}

fn interrumpe_segundo(fraccion: f64, texto: &str) -> R<()> {
    AVISOS.with_borrow_mut(|avisos| avisos.push((fraccion, texto.into())));
    if fraccion == 2.0 / 3.0 { return throw("Interrupted!") }
    Ok(())
}

#[test]
fn interrumpir_el_monitor_conserva_el_aprendizaje_y_el_historial_parciales() {
    let mut gramatica = OTMulti {
        decisionStrategy: Estrategia::OPTIMALITY_THEORY,
        numberOfConstraints: 2,
        constraints: [("C1", 10.0, 1.0), ("C2", 0.0, 0.5)].into_iter().map(|(nombre, ranking, plasticity)| OTConstraint {
            name: Some(nombre.into()), ranking, disharmony: ranking, plasticity,
            ..Default::default()
        }).collect(),
        index: vec![1, 2],
        numberOfCandidates: 2,
        candidates: [("a x", vec![0, 1]), ("a b", vec![1, 0])].into_iter().map(|(texto, marks)| OTCandidate {
            string: Some(texto.into()), numberOfConstraints: 2, marks, ..Default::default()
        }).collect(),
        ..Default::default()
    };
    let mut pares = PairDistribution::default();
    PairDistribution_add(&mut pares, "a", "b", 1.0);
    let mut historia = None;

    progreso::instala_monitor(Some(interrumpe_segundo));
    instala_dibujo_rankings(Some(registra_fotograma));
    let resultado = OTMulti_PairDistribution_learn(
        &mut gramatica, &pares, 0.0, Regla::SYMMETRIC_ALL, 1, 1.0, 3, 1.0, 1, 0.0, 1, &mut historia,
    );
    progreso::instala_monitor(None);
    instala_dibujo_rankings(None);

    let error = resultado.unwrap_err().0;
    assert!(error.contains("Interrupted!\nOnly 1 input-output pairs out of 3 were processed."));
    assert!(error.ends_with(": learning from partial pairs not completed."));
    assert_eq!(AVISOS.take(), [
        (0.0, String::from("Learning from partial pairs...")),
        (1.0 / 3.0, String::from("Processing partial pair 1 out of 3:\n      a     b")),
        (2.0 / 3.0, String::from("Processing partial pair 2 out of 3:\n      a     b")),
        (1.0, String::new()),
    ]);
    assert_eq!(FOTOGRAMAS.take(), [
        Fotograma { dato: 1, total: 3, altura: 1.0, limites: (-45.0, 55.0), divisor: 2.0, rankings: vec![10.0, 0.0] },
        Fotograma { dato: 2, total: 3, altura: 1.0, limites: (-45.25, 54.75), divisor: 2.0, rankings: vec![9.0, 0.5] },
    ]);
    assert_eq!(gramatica.constraints[0].ranking, 9.0);
    assert_eq!(gramatica.constraints[1].ranking, 0.5);
    let historia = historia.unwrap();
    let filas = &historia.rows.at;
    assert_eq!(filas.len(), 4);
    assert_eq!(filas[0].cells[1].string.as_deref(), Some("(initial)"));
    assert_eq!(filas[1].cells[0].string.as_deref(), Some("1"));
    assert_eq!(filas[1].cells[1].string.as_deref(), Some("a"));
    assert_eq!(filas[1].cells[2].string.as_deref(), Some("b"));
    assert_eq!(filas[1].cells[3].string.as_deref(), Some("9"));
    assert_eq!(filas[2].cells[0].string, None);
}

#[test]
fn fallo_al_crear_el_historial_cierra_el_monitor() {
    let mut historia = None;
    progreso::instala_monitor(Some(interrumpe_segundo));
    let resultado = OTMulti_PairDistribution_learn(
        &mut OTMulti::default(), &PairDistribution::default(), 0.0,
        Regla::SYMMETRIC_ALL, 1, 1.0, 1, 1.0, 1, 0.0, -1, &mut historia,
    );
    progreso::instala_monitor(None);

    let error = resultado.unwrap_err().0;
    assert!(error.starts_with("Table: the requested row number (1) exceeds my number of rows (0).\nTable: numeric value not set.\n"));
    assert!(error.contains(": history not created.\n"));
    assert!(error.ends_with(": learning from partial pairs not completed."));
    assert!(historia.is_none());
    assert_eq!(AVISOS.take(), [
        (0.0, String::from("Learning from partial pairs...")),
        (1.0, String::new()),
    ]);
}
