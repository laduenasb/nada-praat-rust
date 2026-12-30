// SPDX-License-Identifier: GPL-3.0-or-later
use praat_algoritmos::comun::por_cuadros;
use praat_interprete::Praat;
use praat_melder::hilos::{ajustes, AjustesHilos, MelderThread_computeNumberOfThreads};
use praat_numeros::numrandom::NUMrandom_getChannel;
use praat_ordenes::anfitrion::Ventana;
use std::rc::Rc;

#[test]
fn depurar_hilos_cambia_el_reparto_de_los_cuadros() {
    let ventana = Rc::new(Ventana::new());
    let mut praat = Praat::new(ventana);
    assert_eq!(ajustes(), AjustesHilos::FABRICA);
    let calcula_canales = || {
        let mut cuadros = [usize::MAX; 23];
        por_cuadros(&mut cuadros, 10, || Ok(NUMrandom_getChannel() as usize), |canal, _, cuadro| {
            *cuadro = *canal;
            Ok(())
        }).unwrap();
        cuadros
    };

    praat.praat_executeScriptFromText("Debug multi-threading: 0, 3, 1, 1\n").unwrap();
    assert_eq!(ajustes(), AjustesHilos {
        useMultithreading: false,
        maximumNumberOfConcurrentThreads: 3,
        minimumNumberOfElementsPerThread: 1,
        traceThreads: true,
    });
    assert_eq!(calcula_canales(), [0; 23]);

    praat.praat_executeScriptFromText("Debug multi-threading: 1, 3, 1, 0\n").unwrap();
    let canales = calcula_canales();
    assert_eq!(&canales[..8], &[1; 8]);
    assert_eq!(&canales[8..16], &[2; 8]);
    assert_eq!(&canales[16..], &[0; 7]);
    // El maestro libera a los demás al destruir su espacio de trabajo,
    // después de señalar que su primer cuadro falló.
    use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
    struct Libera<'a>(&'a AtomicBool);
    impl Drop for Libera<'_> {
        fn drop(&mut self) { self.0.store(true, SeqCst); }
    }
    let libre = AtomicBool::new(false);
    let mut vistos = [false; 23];
    let error = por_cuadros(&mut vistos, 10,
        || Ok((NUMrandom_getChannel() == 0).then(|| Libera(&libre))),
        |maestro, _, visto| {
            *visto = true;
            if maestro.is_some() { return praat_melder::throw("Interrupted!") }
            let inicio = std::time::Instant::now();
            while !libre.load(SeqCst) && inicio.elapsed().as_secs() < 3 { std::thread::yield_now(); }
            Ok(())
        }).unwrap_err();
    assert_eq!(error.0, "Interrupted!");
    assert!(vistos[16]);
    assert!(vistos.iter().enumerate().all(|(i, &v)| !v || [0, 8, 16].contains(&i)));
    assert_eq!(calcula_canales(), canales);
    assert!(!ajustes().traceThreads);

    praat.praat_executeScriptFromText("Debug multi-threading: 1, 999999999, 1, 0\n").unwrap();
    // Comprueba el límite sin lanzar hilos ni reservar cuadros.
    assert_eq!(MelderThread_computeNumberOfThreads(1_000_000, 10), 400);

    praat.praat_executeScriptFromText("Debug multi-threading: 1, 3, -1, 0\n").unwrap();
    assert_eq!(MelderThread_computeNumberOfThreads(9, 10), 1);
    praat.praat_executeScriptFromText("Debug multi-threading: 1, 0, 0, 0\n").unwrap();
    assert_eq!(ajustes(), AjustesHilos::FABRICA);
}
