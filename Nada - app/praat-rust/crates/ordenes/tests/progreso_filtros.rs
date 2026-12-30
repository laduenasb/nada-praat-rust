// SPDX-License-Identifier: GPL-3.0-or-later
use praat_interprete::Praat;
use praat_melder::{progreso, R};
use praat_ordenes::anfitrion::Ventana;
use std::{cell::RefCell, rc::Rc};

thread_local! {
    static AVISOS: RefCell<Vec<(f64, String)>> = RefCell::default();
}

fn recibe(fraccion: f64, texto: &str) -> R<()> {
    AVISOS.with(|avisos| avisos.borrow_mut().push((fraccion, texto.to_owned())));
    Ok(())
}

#[test]
fn quitar_ruido_interrumpe_y_no_divide_por_un_paso_nulo() {
    use praat_ordenes::{dw::Sound_reduceNoiseBySpectralSubtraction_mono as reduce, fon::Sound_createSimple};
    let mut s = Sound_createSimple(1, 0.1, 8000.0).unwrap();
    for (i, x) in s.z.row_mut(1).iter_mut().enumerate() {
        *x = ((i * 37 % 101) as f64 - 50.0) / 64.0;
    }
    assert!(reduce(&s, &s, 0.00025, -20.0).err().unwrap().0.contains("four samples"));
    progreso::instala(Some(interrumpe));
    assert!(reduce(&s, &s, 0.02, -20.0).err().unwrap().0.contains("Interrupted!"));
    let v = AVISOS.take();
    assert_eq!(v[0], (0.0, "Remove noise".into()));
    assert_eq!(v[1], (0.05, "Remove noise: frame 1 out of 20.".into()));
    assert_eq!(v[2], (1.0, String::new()));
    progreso::instala(Some(recibe));
    let limpio = reduce(&s, &s, 0.02, -20.0).unwrap();
    assert_eq!(limpio.nx, s.nx);
    let v = AVISOS.take();
    assert_eq!(v.len(), 4);
    assert_eq!(v[2], (0.55, "Remove noise: frame 11 out of 20.".into()));
    progreso::instala(None);
}

fn interrumpe(fraccion: f64, texto: &str) -> R<()> {
    recibe(fraccion, texto)?;
    if fraccion > 0.0 && fraccion < 1.0 {
        return praat_melder::throw("Interrupted!");
    }
    Ok(())
}

#[test]
fn progreso_y_cancelacion_en_filtros_y_espectrogramas() {
    let mut praat = Praat::new(Rc::new(Ventana::new()));
    praat.praat_executeScriptFromText(concat!(
        "Create Sound from formula: \"test\", 1, 0, 0.225, 8000, ~ 0.4*sin(2*pi*185*x)\n",
        "To Pitch: 0.01, 75, 600\n",
    )).unwrap();

    // La duración menos la ventana de 0.030 s da 20 cuadros a intervalos de 0.01 s.
    for (accion, titulo, prefijo, separador, necesita_pitch) in [
        ("To BarkFilter: 0.015, 0.01, 1, 1, 0", "Sound to BarkFilter...", "BarkFilter analysis: frame ", " from ", false),
        ("To MelFilter: 0.015, 0.01, 100, 100, 0", "Sound to MelFilter...", "Frame ", " out of ", false),
        ("To FormantFilter: 0.015, 0.01, 100, 50, 0, 1.1", "Sound & Pitch: To FormantFilter...", "Frame ", " out of ", true),
        ("To BarkSpectrogram: 0.015, 0.01, 1, 1, 0", "Sound to BarkSpectrogram...", "BarkSpectrogram analysis: frame ", " from ", false),
        ("To MelSpectrogram: 0.015, 0.01, 100, 100, 0", "Sound to MelSpectrogram...", "Frame ", " out of ", false),
        ("To Spectrogram (pitch-dependent): 0.015, 0.01, 100, 50, 0, 1.1", "Sound & Pitch: To Spectrogram...", "Frame ", " out of ", true),
    ] {
        let seleccion = if necesita_pitch {
            "selectObject: \"Sound test\"\nplusObject: \"Pitch test\"\n"
        } else {
            "selectObject: \"Sound test\"\n"
        };
        let guion = format!("{seleccion}{accion}\n");
        let primero = (1.0 / 20.0, format!("{prefijo}1{separador}20."));
        let comienzo = (0.0, titulo.to_owned());
        let cierre = (1.0, String::new());

        progreso::instala(Some(interrumpe));
        praat.praat_executeScriptFromText(&format!("{seleccion}noprogress noprogress {accion}\n")).unwrap();
        assert!(AVISOS.take().is_empty(), "{accion}");
        let error = praat.praat_executeScriptFromText(&guion).unwrap_err();
        assert!(error.0.contains("Interrupted!"), "{accion}: {}", error.0);
        assert_eq!(AVISOS.take(), [comienzo.clone(), primero.clone(), cierre.clone()], "{accion}");
        assert!(progreso::estimado().is_none());

        progreso::instala(Some(recibe));
        praat.praat_executeScriptFromText(&guion).unwrap();
        assert_eq!(AVISOS.take(), [
            comienzo,
            primero,
            (11.0 / 20.0, format!("{prefijo}11{separador}20.")),
            cierre,
        ], "{accion}");
    }
    progreso::instala(None);
}
