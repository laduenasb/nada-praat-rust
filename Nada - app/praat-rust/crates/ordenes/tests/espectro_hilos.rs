// SPDX-License-Identifier: GPL-3.0-or-later
use praat_algoritmos::comun::HUBO_HILOS;
use praat_melder::hilos::MelderThread_debugMultithreading;
use praat_objetos::enums::kSound_to_Spectrogram_windowShape;
use praat_ordenes::fon::{Sound_createSimple, Sound_to_Spectrogram_e};
use std::sync::atomic::Ordering::Relaxed;

#[test]
fn espectrograma_reparte_los_cuadros_y_conserva_las_bandas() {
    let mut sonido = Sound_createSimple(2, 0.25, 8000.0).unwrap();
    for (i, muestra) in sonido.z.row_mut(1).iter_mut().enumerate() {
        *muestra = ((i * 37 % 101) as f64 - 50.0) / 64.0;
    }
    for (i, muestra) in sonido.z.row_mut(2).iter_mut().enumerate() {
        *muestra = ((i * 19 % 67) as f64 - 33.0) / 64.0;
    }
    let analiza = || {
        Sound_to_Spectrogram_e(
            &sonido, 0.015, 3900.0, 0.002, 25.0,
            kSound_to_Spectrogram_windowShape::GAUSSIAN,
            8.0, 8.0,
        ).unwrap()
    };

    HUBO_HILOS.store(false, Relaxed);
    MelderThread_debugMultithreading(false, 3, 0, false);
    let serie = analiza();
    assert!(!HUBO_HILOS.load(Relaxed));

    MelderThread_debugMultithreading(true, 3, 0, false);
    let paralelo = analiza();
    MelderThread_debugMultithreading(true, 0, 0, false);
    assert!(HUBO_HILOS.load(Relaxed));
    assert_eq!((paralelo.nx, paralelo.ny), (serie.nx, serie.ny));
    assert_eq!((paralelo.x1, paralelo.dx, paralelo.y1, paralelo.dy), (serie.x1, serie.dx, serie.y1, serie.dy));

    for banda in 1..=serie.z.nrow {
        for (cuadro, (&a, &b)) in serie.z.row(banda).iter().zip(paralelo.z.row(banda)).enumerate() {
            assert!((a - b).abs() <= 1e-12 * a.abs().max(b.abs()).max(1.0),
                "banda {banda}, cuadro {}: {a} != {b}", cuadro + 1);
        }
    }
}
