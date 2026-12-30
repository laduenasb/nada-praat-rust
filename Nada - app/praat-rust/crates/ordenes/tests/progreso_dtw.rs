// SPDX-License-Identifier: GPL-3.0-or-later
use praat_algoritmos::{dwtools::MFCC::MFCC_create, lpc::Cepstrumc::Cepstrumc_create};
use praat_interprete::{anfitrion::Anfitrion, Praat};
use praat_melder::{progreso, R};
use praat_ordenes::anfitrion::Ventana;
use std::{cell::RefCell, rc::Rc};

thread_local! {
    static AVISOS: RefCell<Vec<(f64, String)>> = const { RefCell::new(Vec::new()) };
}

fn registra(fraccion: f64, texto: &str) -> R<()> {
    AVISOS.with(|avisos| avisos.borrow_mut().push((fraccion, texto.to_owned())));
    Ok(())
}

fn cancela_distancias(fraccion: f64, texto: &str) -> R<()> {
    registra(fraccion, texto)?;
    if texto.starts_with("Calculate distances:") {
        return praat_melder::throw("Interrupted!");
    }
    Ok(())
}

fn cancela_camino(fraccion: f64, texto: &str) -> R<()> {
    registra(fraccion, texto)?;
    if texto.starts_with("Calculate time warp:") {
        return praat_melder::throw("Interrupted!");
    }
    Ok(())
}

#[test]
fn dtw_notifica_distancias_y_camino_y_cierra_ambas_etapas_al_cancelar() {
    let ventana = Rc::new(Ventana::new());
    let mut praat = Praat::new(ventana.clone());
    praat.praat_executeScriptFromText(concat!(
        "Create simple Matrix: \"a\", 2, 13, ~ col * row\n",
        "Create simple Matrix: \"b\", 2, 13, ~ col * row + 0.25\n",
    )).unwrap();
    for (nombre, desplazamiento) in [("a", 0.0), ("b", 0.25)] {
        let mut mfcc = MFCC_create(0.0, 0.13, 13, 0.01, 0.005, 1, 0.0, 1000.0);
        let mut cepstrum = Cepstrumc_create(0.0, 0.13, 13, 0.01, 0.005, 1, 8000.0);
        for (i, (m, c)) in mfcc.frame.iter_mut().zip(&mut cepstrum.frame).enumerate() {
            let valor = i as f64 + desplazamiento;
            m.numberOfCoefficients = 1;
            m.c = vec![valor];
            c.nCoefficients = 1;
            c.c = vec![valor];
        }
        ventana.nuevo(Box::new(mfcc), None, nombre).unwrap();
        ventana.nuevo(Box::new(cepstrum), None, nombre).unwrap();
    }
    let cierre = (1.0, String::new());
    for (clase, args, titulo, unidad, anidado) in [
        ("Matrix", "2, 0, 0", "Matrices to DTW: Calculate distances...", "column", true),
        ("MFCC", "1, 0, 0, 0, 0.056, 0, 0", "CCs to DTW", "frame", false),
        ("Cepstrumc", "1, 0, 0, 0, 0.056, 0, 0", "", "frame", true),
    ] {
        let seleccion = format!("selectObject: \"{clase} a\"\nplusObject: \"{clase} b\"\n");
        let accion = format!("To DTW: {args}, \"no restriction\"\n");
        let guion = format!("{seleccion}{accion}");
        let inicio = (0.0, titulo.to_owned());
        let distancias: Vec<_> = (1..=13).filter(|i| clase == "Cepstrumc" || i % 10 == 1)
            .map(|i| {
                let factor = if clase == "Cepstrumc" { 1.0 } else { 0.999 };
                (factor * i as f64 / 13.0, format!("Calculate distances: {unidad} {i} from 13."))
            }).collect();
        let inicio_camino = (0.0, "DTW & Polygon: Find path...".to_owned());
        let paso_camino = (0.999 * 2.0 / 13.0, "Calculate time warp: frame 2 from 13.".to_owned());
        let mut previo = vec![inicio.clone()];
        previo.extend(distancias.iter().cloned());
        if !anidado { previo.push(cierre.clone()); }
        previo.push(inicio_camino);
        previo.push(paso_camino);

        progreso::instala(Some(cancela_distancias));
        praat.praat_executeScriptFromText(&format!("{seleccion}noprogress noprogress {accion}")).unwrap();
        assert!(AVISOS.take().is_empty(), "{clase}");
        let objetos = ventana.objetos().len();
        let error = praat.praat_executeScriptFromText(&guion).unwrap_err();
        assert!(error.0.contains("Interrupted!"), "{clase}: {}", error.0);
        assert_eq!(ventana.objetos().len(), objetos, "{clase}");
        assert_eq!(AVISOS.take(), [inicio, distancias[0].clone(), cierre.clone()], "{clase}");

        progreso::instala(Some(cancela_camino));
        let error = praat.praat_executeScriptFromText(&guion).unwrap_err();
        assert!(error.0.contains("Interrupted!"), "{clase}: {}", error.0);
        assert_eq!(ventana.objetos().len(), objetos, "{clase}");
        let mut fallido = previo.clone();
        fallido.push(cierre.clone());
        if anidado { fallido.push(cierre.clone()); }
        assert_eq!(AVISOS.take(), fallido, "{clase}");

        progreso::instala(Some(registra));
        praat.praat_executeScriptFromText(&guion).unwrap();
        previo.push((0.999 * 12.0 / 13.0, "Calculate time warp: frame 12 from 13.".into()));
        previo.push(cierre.clone());
        if anidado { previo.push(cierre.clone()); }
        assert_eq!(AVISOS.take(), previo, "{clase}");
        assert_eq!(ventana.objetos().len(), objetos + 1, "{clase}");
    }
    progreso::instala(None);
}
