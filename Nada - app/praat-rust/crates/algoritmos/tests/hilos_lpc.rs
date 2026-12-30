// SPDX-License-Identifier: GPL-3.0-or-later
use praat_algoritmos::comun::HUBO_HILOS;
use praat_algoritmos::lpc::LPC::LPC_createCompletelyInitialized;
use praat_algoritmos::lpc::LPC_and_Formant::{Formant_create, Formant_Frame_init, Formant_to_LPC};
use praat_algoritmos::lpc::LPC_and_LineSpectralFrequencies::{
    LPC_to_LineSpectralFrequencies, LineSpectralFrequencies_to_LPC,
};
use praat_melder::hilos::MelderThread_debugMultithreading;
use std::sync::atomic::Ordering::Relaxed;

#[test]
fn el_reparto_lpc_aplica_el_ajuste_y_reinicia_las_raices_por_hilo() {
    let periodo = 1.0 / 8000.0;
    let mut lpc = LPC_createCompletelyInitialized(0.0, 0.23, 23, 0.01, 0.005, 1, periodo);
    let mut formant = Formant_create(0.0, 0.23, 23, 0.01, 0.005, 1);
    for (i, (l, f)) in lpc.d_frames.iter_mut().zip(&mut formant.frames).enumerate() {
        l.a[0] = -0.5;
        Formant_Frame_init(f, 1);
        f.intensity = 1.0;
        f.formant[0].frequency = 500.0 + i as f64;
        f.formant[0].bandwidth = 50.0;
    }
    // El noveno cuadro no tiene raíz en [-2, 2]. Con tres hilos es el primero del segundo hilo.
    lpc.d_frames[8].a[0] = 3.0;
    MelderThread_debugMultithreading(false, 3, 1, false);
    let serie = LPC_to_LineSpectralFrequencies(&lpc, 0.02).unwrap();
    let formant_serie = Formant_to_LPC(&formant, periodo).unwrap();
    let lpc_serie = LineSpectralFrequencies_to_LPC(&serie).unwrap();
    assert!((lpc_serie.d_frames[0].a[0] + 0.5).abs() < 1e-10);
    assert!(!HUBO_HILOS.swap(false, Relaxed));
    assert_eq!(serie.d_frames[8].frequencies, serie.d_frames[7].frequencies);

    MelderThread_debugMultithreading(true, 3, 1, false);
    let paralelo = LPC_to_LineSpectralFrequencies(&lpc, 0.02).unwrap();
    assert!(HUBO_HILOS.swap(false, Relaxed));
    assert_eq!(paralelo.d_frames[8].frequencies.len(), 1);
    assert!((paralelo.d_frames[8].frequencies[0] - 2000.0).abs() < 1e-9);
    assert!((paralelo.d_frames[7].frequencies[0] - serie.d_frames[7].frequencies[0]).abs() < 1e-9);

    let formant_paralelo = Formant_to_LPC(&formant, periodo).unwrap();
    assert!(HUBO_HILOS.swap(false, Relaxed));
    let lpc_paralelo = LineSpectralFrequencies_to_LPC(&serie).unwrap();
    assert!(HUBO_HILOS.swap(false, Relaxed));
    for (serie, paralelo) in [(formant_serie, formant_paralelo), (lpc_serie, lpc_paralelo)] {
        for (a, b) in serie.d_frames.iter().zip(&paralelo.d_frames) {
            assert_eq!(a.gain, b.gain);
            assert_eq!(a.nCoefficients, b.nCoefficients);
            assert!(a.a.iter().zip(&b.a).all(|(x, y)| (x - y).abs() < 1e-12));
        }
    }
    MelderThread_debugMultithreading(true, 0, 0, false);
}
