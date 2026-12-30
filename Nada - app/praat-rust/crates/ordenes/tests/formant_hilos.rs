// SPDX-License-Identifier: GPL-3.0-or-later
use praat_algoritmos::comun::HUBO_HILOS;
use praat_melder::hilos::MelderThread_debugMultithreading;
use praat_ordenes::fon::{Sound_createSimple, Sound_to_Formant_burg};
use std::sync::atomic::Ordering::Relaxed;

#[test]
fn burg_reparte_los_cuadros_y_conserva_el_analisis() {
    let frecuencia_muestreo = 8000.0;
    let mut sonido = Sound_createSimple(1, 0.2, frecuencia_muestreo).unwrap();
    for (i, muestra) in sonido.z.row_mut(1).iter_mut().enumerate() {
        let t = i as f64 / frecuencia_muestreo;
        *muestra = (std::f64::consts::TAU * 500.0 * t).sin()
            + 0.2 * (std::f64::consts::TAU * 700.0 * t).sin();
    }

    let analiza = || Sound_to_Formant_burg(&sonido, 0.005, 1.0, 4000.0, 0.025, 50.0);

    MelderThread_debugMultithreading(false, 3, 1, false);
    let serie = analiza().unwrap();
    assert!(!HUBO_HILOS.swap(false, Relaxed));

    MelderThread_debugMultithreading(true, 3, 1, false);
    let paralelo = analiza().unwrap();
    assert!(HUBO_HILOS.swap(false, Relaxed));
    assert!(serie.frames.iter().any(|f| f.numberOfFormants > 0));
    assert_eq!(serie.frames.len(), paralelo.frames.len());
    for (a, b) in serie.frames.iter().zip(&paralelo.frames) {
        assert_eq!(a.numberOfFormants, b.numberOfFormants);
        assert!((a.intensity - b.intensity).abs() < 1e-12);
        for (x, y) in a.formant.iter().zip(&b.formant) {
            assert!((x.frequency - y.frequency).abs() < 1e-6);
            assert!((x.bandwidth - y.bandwidth).abs() < 1e-6);
        }
    }

    let error = Sound_to_Formant_burg(&sonido, 0.005, 1.0, 4000.0, 0.0001, 50.0)
        .err().expect("la ventana es demasiado corta");
    assert!(error.0.contains("Window too short."));
    assert!(error.0.contains("formant analysis (Burg) not performed."));
    assert!(!HUBO_HILOS.load(Relaxed));
    MelderThread_debugMultithreading(true, 0, 0, false);
}
