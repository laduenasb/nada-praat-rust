// SPDX-License-Identifier: GPL-3.0-or-later
use praat_interprete::{anfitrion::Anfitrion, Praat};
use praat_melder::{progreso, R};
use praat_objetos::clases::{OTGrammar, OTGrammarFixedRanking, OTHistory, PairDistribution, Strings};
use praat_ordenes::{alg::{self, instala_dibujo_rankings}, anfitrion::Ventana};
use std::{cell::RefCell, rc::Rc};

thread_local! {
    static AVISOS: RefCell<Vec<(f64, String)>> = const { RefCell::new(Vec::new()) };
    static FOTOGRAMAS: RefCell<Vec<(i64, i64, f64, Vec<f64>)>> = const { RefCell::new(Vec::new()) };
}

fn registra(fraccion: f64, texto: &str) -> R<()> {
    AVISOS.with(|v| v.borrow_mut().push((fraccion, texto.to_owned())));
    Ok(())
}

#[test]
fn conversiones_otgrammar_anuncian_cada_entrada_y_cierran_al_cancelar() {
    let mut praat = Praat::new(Rc::new(Ventana::new()));
    praat.praat_executeScriptFromText("Create NoCoda grammar\n").unwrap();
    progreso::instala_monitor(Some(|_, _| panic!("Se abrió el monitor")));
    for (orden, titulo) in [
        ("To output Distributions: 1, 0", "OTGrammar: compute output distribution."),
        ("To PairDistribution: 1, 0", "OTGrammar: compute output distribution."),
        ("Measure typology", "Measuring typology..."),
    ] {
        let guion = format!("selectObject: \"OTGrammar NoCoda\"\n{orden}\n");
        progreso::instala(Some(registra));
        praat.praat_executeScriptFromText(&guion).unwrap();
        let esperado = [
            (0.0, titulo.to_owned()),
            (0.25, "Measuring input \"pat\"".to_owned()),
            (0.75, "Measuring input \"pa\"".to_owned()),
            (1.0, String::new()),
        ];
        assert_eq!(AVISOS.take(), esperado);

        progreso::instala(Some(|f, t| {
            registra(f, t)?;
            if f == 0.25 { return praat_melder::throw("Interrupted!"); }
            Ok(())
        }));
        let error = praat.praat_executeScriptFromText(&guion).unwrap_err();
        assert!(error.0.contains("Interrupted!"), "{}", error.0);
        assert_eq!(AVISOS.take(), [esperado[0].clone(), esperado[1].clone(), esperado[3].clone()]);
    }
    progreso::instala(None);
    progreso::instala_monitor(None);
}

#[test]
fn aprendizaje_otgrammar_dibuja_y_cierra_el_monitor_al_cancelar() {
    let ventana = Rc::new(Ventana::new());
    let mut praat = Praat::new(ventana.clone());
    praat.praat_executeScriptFromText(concat!(
        "Create NoCoda grammar\n",
        "To PairDistribution: 1, 0\n",
        "Rename: \"pares\"\n",
    )).unwrap();
    let mut salidas = alg::Distributions_create(1, 1).unwrap();
    salidas.rowLabels[0] = Some("pa".into());
    salidas.data[(1, 1)] = 1.0;
    ventana.nuevo(Box::new(salidas), None, "salidas").unwrap();
    instala_dibujo_rankings(Some(|dato, total, altura, limites, divisor, rankings| {
        assert_eq!(limites, (50.0, 150.0));
        assert_eq!(divisor, 14.0);
        FOTOGRAMAS.with(|v| v.borrow_mut().push((dato, total, altura, rankings.to_vec())));
    }));
    progreso::instala(Some(|_, _| panic!("Se abrió la ventana de progreso")));
    for (seleccion, orden, titulo, mensaje, altura) in [
        ("PairDistribution pares", "Learn: 0, \"Symmetric all\", 1, 401, 0.1, 1, 0, 1, 1",
            "Learning with full knowledge...", "Processing input-output pair", 1.0),
        ("Distributions salidas", "Learn from partial outputs: 1, 0, \"Symmetric all\", 1, 401, 0.1, 1, 0, 1, 1, 1",
            "Learning with limited knowledge...", "Processing partial output", 10.0),
    ] {
        progreso::instala_monitor(Some(|f, t| {
            registra(f, t)?;
            if f == 2.0 / 401.0 { return praat_melder::throw("Interrupted!"); }
            Ok(())
        }));
        let seleccion = format!("selectObject: \"OTGrammar NoCoda\", \"{seleccion}\"\n");
        let resultado = praat.praat_executeScriptFromText(&format!("{seleccion}{orden}\n"));
        if altura == 1.0 {
            let error = resultado.unwrap_err();
            assert!(error.0.contains("Interrupted!"), "{}", error.0);
            assert!(error.0.contains("Only 1 input-output pairs out of 401 were processed."), "{}", error.0);
        } else {
            // La orden de aprendizaje parcial entrega la historia tras mostrar el error.
            resultado.unwrap();
            let objetos = ventana.objetos();
            let historia = objetos.last().unwrap().objeto.borrow();
            let historia = historia.as_any().downcast_ref::<OTHistory>().unwrap();
            assert_eq!(historia.rowLabels[1].as_deref(), Some("pa"));
            assert!(historia.rowLabels[3].is_none());
            let gramatica = objetos[0].objeto.borrow();
            let gramatica = gramatica.as_any().downcast_ref::<OTGrammar>().unwrap();
            assert!(gramatica.tableaus.iter().flat_map(|t| &t.candidates)
                .all(|c| c.numberOfPotentialPartialOutputsMatching == 0 && c.partialOutputMatches.is_empty()));
        }
        let avisos = AVISOS.take();
        assert_eq!(avisos.len(), 4);
        assert_eq!(avisos[0], (0.0, titulo.to_owned()));
        for dato in 1..=2 {
            assert_eq!(avisos[dato].0, dato as f64 / 401.0);
            assert!(avisos[dato].1.starts_with(&format!("{mensaje} {dato} out of 401: ")));
        }
        assert_eq!(avisos[3], (1.0, String::new()));
        assert_eq!(FOTOGRAMAS.take(), [(2, 401, altura, vec![100.0, 90.0])]);

        praat.praat_executeScriptFromText(&format!("{seleccion}noprogress {orden}\n")).unwrap();
        assert!(AVISOS.take().is_empty());
        assert!(FOTOGRAMAS.take().is_empty());
    }
    progreso::instala(None);
    progreso::instala_monitor(None);
    instala_dibujo_rankings(None);
}

#[test]
fn rankings_obligatorios_restauran_la_gramatica_y_suprimen_el_monitor_anidado() {
    let mut gramatica = alg::OTGrammar_create_NoCoda_grammar().unwrap();
    gramatica.fixedRankings.push(OTGrammarFixedRanking { higher: 1, lower: 2 });
    gramatica.numberOfFixedRankings = 1;
    let mut original = OTGrammar::default();
    gramatica.v1_copy(&mut original);
    let mut pares = PairDistribution::default();
    alg::PairDistribution_add(&mut pares, "pa", "pa", 1.0);
    let mut salidas = alg::Distributions_create(1, 1).unwrap();
    salidas.rowLabels[0] = Some("pa".into());
    salidas.data[(1, 1)] = 1.0;

    progreso::instala_monitor(Some(|_, _| panic!("Se abrió el monitor anidado")));
    let primera = r"1/2: Trying ranking N\s{O}C\s{ODA} >> P\s{ARSE}";
    let segunda = r"2/2: Trying ranking P\s{ARSE} >> N\s{O}C\s{ODA}";
    let inicio = (0.0, "Finding obligatory rankings.".to_owned());
    let cierre = (1.0, String::new());
    for usa_pares in [true, false] {
        let ejecuta = |gramatica: &mut OTGrammar| {
            let mut info = String::new();
            if usa_pares {
                alg::OTGrammar_PairDistribution_listObligatoryRankings(gramatica, &pares, &mut info)
            } else {
                alg::OTGrammar_Distributions_listObligatoryRankings(gramatica, &salidas, 1, &mut info)
            }
        };
        progreso::instala(Some(|f, t| {
            registra(f, t)?;
            if f == 0.5 { return praat_melder::throw("Interrupted!"); }
            Ok(())
        }));
        let error = ejecuta(&mut gramatica).unwrap_err();
        assert!(error.0.contains("Interrupted!"), "{}", error.0);
        assert!(gramatica.v1_equal(&original));
        assert_eq!(AVISOS.take(), [
            inicio.clone(), (0.0, primera.to_owned()), (0.5, segunda.to_owned()), cierre.clone(),
        ]);

        progreso::instala(Some(registra));
        ejecuta(&mut gramatica).unwrap();
        assert!(gramatica.v1_equal(&original));
        let mut esperado = vec![inicio.clone(), (0.0, primera.to_owned()), (0.5, segunda.to_owned())];
        if usa_pares {
            esperado.extend([(0.0, String::new()), cierre.clone()]);
        }
        esperado.push(cierre.clone());
        assert_eq!(AVISOS.take(), esperado);
    }
    progreso::instala(None);
    progreso::instala_monitor(None);
}

#[test]
fn tabular_rankings_anuncia_la_permutacion_y_cierra_al_cancelar() {
    let gramatica = alg::OTGrammar_create_NoCoda_grammar().unwrap();
    let entrada = Strings { numberOfStrings: 1, strings: vec![Some("pa".into())], ..Default::default() };
    progreso::instala(Some(|f, t| {
        registra(f, t)?;
        if f == 0.25 { return praat_melder::throw("Interrupted!"); }
        Ok(())
    }));
    let error = alg::OTGrammar_tabulateAllCorrectRankings(&gramatica, &entrada, &entrada).unwrap_err();
    assert!(error.0.contains("Interrupted!"), "{}", error.0);
    let esperado = [
        (0.0, "Tabulating all correct rankings...".to_owned()),
        (0.25, "Testing permutation 0 out of 2 (0 correct)".to_owned()),
        (1.0, String::new()),
    ];
    assert_eq!(AVISOS.take(), esperado);
    progreso::instala(Some(registra));
    let tabla = alg::OTGrammar_tabulateAllCorrectRankings(&gramatica, &entrada, &entrada).unwrap();
    assert_eq!(tabla.rows.at.len(), 2);
    assert_eq!(AVISOS.take(), esperado);
    progreso::instala(None);
}
