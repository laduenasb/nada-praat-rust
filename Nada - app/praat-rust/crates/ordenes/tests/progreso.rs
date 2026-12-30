// SPDX-License-Identifier: GPL-3.0-or-later
use praat_interprete::Praat;
use praat_melder::{progreso, R};
use praat_ordenes::anfitrion::Ventana;
use std::{cell::RefCell, rc::Rc};

thread_local! {
    static AVISOS: RefCell<Vec<(f64, String)>> = RefCell::default();
}

fn recibe(p: f64, texto: &str) -> R<()> {
    AVISOS.with(|a| a.borrow_mut().push((p, texto.to_owned())));
    Ok(())
}

fn interrumpe(p: f64, texto: &str) -> R<()> {
    recibe(p, texto)?;
    if p > 0.0 && p < 1.0 { return praat_melder::throw("Interrupted!"); }
    Ok(())
}

#[test]
fn el_maestro_notifica_y_al_cancelar_cierra_el_progreso() {
    let mut praat = Praat::new(Rc::new(Ventana::new()));
    praat.praat_executeScriptFromText(concat!(
        "Debug multi-threading: 1, 3, 1, 0\n",
        "s = Create Sound from formula: \"test\", 1, 0, 0.34, 8000, ~ 0.4*sin(2*pi*185*x)\n"
    )).unwrap();
    progreso::instala(Some(recibe));
    praat.praat_executeScriptFromText("noprogress noprogress To Pitch: 0.01, 75, 600\n").unwrap();
    assert!(AVISOS.take().is_empty());
    let pitch = "selectObject: \"Sound test\"\nTo Pitch: 0.01, 75, 600\n";
    praat.praat_executeScriptFromText(pitch).unwrap();
    let avisos = AVISOS.take();
    assert_eq!(avisos.len(), 13);
    assert_eq!(avisos[0], (0.0, "Sound to Pitch...".into()));
    assert!((avisos[1].0 - 0.14).abs() < 1e-12);
    assert_eq!(avisos[1].1, "Sound to Pitch: analysed approximately 2 out of 31 frames");
    assert_eq!(avisos[11], (0.95, "Sound to Pitch: path finder".into()));
    assert_eq!(avisos[12], (1.0, String::new()));
    praat.praat_executeScriptFromText(concat!(
        "selectObject: \"Sound test\"\n",
        "To LPC (burg): 6, 0.025, 0.01, 50\n",
        "To LineSpectralFrequencies: 0.02\n",
        "To LPC\n",
        "To Formant\n",
    )).unwrap();
    let lpc = AVISOS.take();
    // 30 cuadros, diez en el tramo maestro de cada conversión.
    assert_eq!(lpc.len(), 26);
    for (i, titulo) in [(0, "LPC to LineSpectralFrequencies..."), (12, "LineSpectralFrequencies to LPC...")] {
        assert_eq!(lpc[i], (0.0, titulo.into()));
        assert_eq!(lpc[i + 1].1, "Analysed approximately 2 out of 30 frames");
        assert!((lpc[i + 10].0 - 0.931).abs() < 1e-12);
        assert_eq!(lpc[i + 11], (1.0, String::new()));
    }
    // El texto de LPC -> Formant se conserva tal como aparece en Praat.
    assert_eq!(lpc[24], lpc[0]);
    assert_eq!(lpc[25], (1.0, String::new()));
    praat.praat_executeScriptFromText("selectObject: \"Sound test\"\nTo PowerCepstrogram (hillenbrand): 75, 0.01\n").unwrap();
    let cep = AVISOS.take();
    assert_eq!(cep[0], (0.0, "Sound to PowerCepstrogram...".into()));
    assert!(cep.len() >= 5);
    for (i, (_, texto)) in cep[1..cep.len()-1].iter().enumerate() {
        assert!(texto.starts_with(&format!("Cepstrogram analysis of frame {} out of ", 10*i+1)));
    }
    assert_eq!(cep.last().unwrap(), &(1.0, String::new()));
    progreso::instala(Some(interrumpe));
    for accion in ["To Pitch: 0.01, 75, 600", "To Formant (burg): 0.01, 3, 4000, 0.025, 50",
                   "To Spectrogram: 0.012, 3900, 0.005, 50, \"Gaussian\""] {
        let e = praat.praat_executeScriptFromText(&format!("selectObject: \"Sound test\"\n{accion}\n")).unwrap_err();
        assert!(e.0.contains("Interrupted!"), "{}", e.0);
        let v = AVISOS.take();
        assert_eq!(v.len(), 3);
        assert_eq!(v[2], (1.0, String::new()));
        assert!(progreso::estimado().is_none());
    }
    progreso::instala(None);
    praat.praat_executeScriptFromText(pitch).unwrap();
}
