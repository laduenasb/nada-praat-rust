// SPDX-License-Identifier: GPL-3.0-or-later
use praat_interprete::Praat;
use praat_melder::{progreso, R};
use praat_ordenes::anfitrion::Ventana;
use std::{cell::RefCell, rc::Rc};

thread_local! {
    static AVISOS: RefCell<Vec<(f64, String)>> = RefCell::default();
}

fn recibe(f: f64, texto: &str) -> R<()> {
    AVISOS.with(|a| a.borrow_mut().push((f, texto.to_string())));
    Ok(())
}

#[test]
fn tracto_muestra_los_extremos_de_78_tubos_cada_cien_muestras() {
    use praat_ordenes::alg::instala_dibujo_tracto;
    thread_local! {
        static AREAS: RefCell<Vec<[f64; 78]>> = RefCell::default();
    }
    let mut p = Praat::new(Rc::new(Ventana::new()));
    p.praat_executeScriptFromText(concat!(
        "Create Artword: \"prueba\", 0.03\n",
        "Set target: 0.025, 0.5, \"Lungs\"\n",
        "Create Speaker: \"modelo\", \"female\", \"2\"\n",
    )).unwrap();
    let orden = "selectObject: \"Artword prueba\", \"Speaker modelo\"\nTo Sound: 22050, 25, 0, 0, 0, 0, 0, 0, 0, 0, 0\n";
    instala_dibujo_tracto(Some(|min, max, area| {
        AREAS.with(|v| {
            let mut v = v.borrow_mut();
            v.push(*area);
            for i in 0..78 {
                assert_eq!(min[i], v.iter().map(|a| a[i]).fold(100.0, f64::min));
                assert_eq!(max[i], v.iter().map(|a| a[i]).fold(-100.0, f64::max));
            }
        });
    }));
    progreso::instala_monitor(Some(recibe));
    progreso::sin_progreso(|| p.praat_executeScriptFromText(orden)).unwrap();
    assert!(AVISOS.take().is_empty() && AREAS.take().is_empty());
    p.praat_executeScriptFromText(orden).unwrap();
    let areas = AREAS.take();
    assert_eq!(areas.len(), 6);
    assert_ne!(areas[0], areas[5]);
    let v = AVISOS.take();
    assert_eq!(v.len(), 8);
    assert_eq!(v[0], (0.0, "Articulatory synthesis".into()));
    assert_eq!(v[1].1, "Articulatory synthesis: 0.00449 seconds");
    assert_eq!(v[7], (1.0, String::new()));
    progreso::instala_monitor(None);
    instala_dibujo_tracto(None);
}

#[test]
fn hilbert_usa_el_monitor_separado_y_lo_cierra_al_interrumpir() {
    let mut p = Praat::new(Rc::new(Ventana::new()));
    p.praat_executeScriptFromText("Create Sound from formula: \"sonda\", 1, 0, 0.2, 10000, ~ sin(2*pi*180*x)+0.2*sin(2*pi*789*x)\n").unwrap();
    progreso::instala_monitor(Some(recibe));
    progreso::instala(Some(|_, _| panic!("ventana incorrecta")));
    let orden = "To Harmonicity (gne): 500, 800, 1000, 100\n";
    p.praat_executeScriptFromText(&format!("noprogress {orden}")).unwrap();
    assert!(AVISOS.take().is_empty());
    let analiza = format!("selectObject: \"Sound sonda\"\n{orden}");
    p.praat_executeScriptFromText(&analiza).unwrap();
    let v = AVISOS.take();
    assert_eq!(v.len(), 6);
    assert_eq!(v[0], (0.0, "Computing Hilbert envelopes...".into()));
    for i in 1..=4 {
        assert_eq!(v[i], (i as f64 / 4.0, format!("Computing Hilbert envelope {i}...")));
    }
    assert_eq!(v[5], (1.0, String::new()));
    progreso::instala_monitor(Some(|f, t| {
        recibe(f, t)?;
        if f == 0.5 { return praat_melder::throw("Interrupted!") }
        Ok(())
    }));
    let error = p.praat_executeScriptFromText(&analiza).unwrap_err();
    assert!(error.0.contains("Interrupted!"));
    let v = AVISOS.take();
    assert_eq!(v.len(), 4);
    assert_eq!(v[3], (1.0, String::new()));
    progreso::instala_monitor(None);
    progreso::instala(None);
    p.praat_executeScriptFromText(&analiza).unwrap();
}
