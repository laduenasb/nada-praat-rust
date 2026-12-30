// SPDX-License-Identifier: GPL-3.0-or-later
use praat_algoritmos::fon::Sound_create;
use praat_melder::{progreso, throw, R};
use praat_objetos::clases::Sound;
use praat_ordenes::fon::{
    Pitch_create, PointProcess_addPoint, PointProcess_create, PointProcess_Sound_to_Ltas,
    PointProcess_Sound_to_Ltas_harmonics, Sound_Pitch_to_PointProcess_cc,
    Sound_Pitch_to_PointProcess_peaks,
};
use std::{cell::RefCell, f64::consts::TAU};

thread_local! {
    static AVISOS: RefCell<Vec<(f64, String)>> = const { RefCell::new(Vec::new()) };
}

fn recibe(fraccion: f64, texto: &str) -> R<()> {
    AVISOS.with(|avisos| avisos.borrow_mut().push((fraccion, texto.into())));
    Ok(())
}

fn cancela(fraccion: f64, texto: &str) -> R<()> {
    recibe(fraccion, texto)?;
    if fraccion > 0.0 && fraccion < 1.0 {
        return throw("Interrupted!");
    }
    Ok(())
}

fn sonido() -> Sound {
    let paso = 1.0 / 8192.0;
    let mut sonido = Sound_create(1, 0.0, 0.25, 2048, paso, 0.5 * paso);
    for muestra in 1..=2048 {
        let tiempo = (muestra as f64 - 0.5) * paso;
        sonido.z[(1, muestra)] = 0.4 * (TAU * 128.0 * tiempo).sin();
    }
    sonido
}

#[test]
fn encontrar_pulsos_informa_por_intervalo_sonoro_y_respeta_la_supresion() {
    let sonido = sonido();
    let paso = 1.0 / 128.0;
    let mut tono = Pitch_create(0.0, 0.25, 32, paso, 0.5 * paso, 600.0, 2).unwrap();
    for cuadro in &mut tono.frames {
        cuadro.candidates[0].frequency = 128.0;
        cuadro.candidates[0].strength = 1.0;
    }
    let picos = || Sound_Pitch_to_PointProcess_peaks(&sonido, &tono, 1, 0);
    let correlacion = || Sound_Pitch_to_PointProcess_cc(&sonido, &tono);

    progreso::instala(Some(recibe));
    let silencioso = progreso::sin_progreso(correlacion).unwrap();
    assert!(AVISOS.take().is_empty());
    assert!(silencioso.nt > 0);

    assert_eq!(correlacion().unwrap().nt, silencioso.nt);
    assert_eq!(AVISOS.take(), [
        (0.0, "Sound & Pitch: To PointProcess (cc)...".into()),
        (0.5, "Sound & Pitch to PointProcess".into()),
        (1.0, String::new()),
    ]);
    assert!(picos().unwrap().nt > 0);
    let avisos_picos = AVISOS.take();
    assert_eq!(avisos_picos, [
        (0.0, "Sound & Pitch: To PointProcess (peaks)...".into()),
        (0.5, "Sound & Pitch: To PointProcess".into()),
        (1.0, String::new()),
    ]);

    progreso::instala(Some(cancela));
    let error = picos().unwrap_err();
    assert!(error.0.contains("Interrupted!"));
    assert!(error.0.contains("not converted to PointProcess (peaks)"));
    assert_eq!(AVISOS.take(), avisos_picos);
    progreso::instala(None);
}

#[test]
fn ltas_informa_por_pulso_y_cierra_al_cancelar() {
    let sonido = sonido();
    let mut pulsos = PointProcess_create(0.0, 0.25, 5).unwrap();
    progreso::instala(Some(recibe));
    assert!(PointProcess_Sound_to_Ltas(&pulsos, &sonido, 3000.0, 100.0, 0.001, 0.02, 1.3).is_err());
    assert!(AVISOS.take().is_empty());
    for pulso in 5..=9 {
        PointProcess_addPoint(&mut pulsos, pulso as f64 / 128.0).unwrap();
    }
    let ltas = || PointProcess_Sound_to_Ltas(&pulsos, &sonido, 3000.0, 100.0, 0.001, 0.02, 1.3);
    let armonicos = || PointProcess_Sound_to_Ltas_harmonics(&pulsos, &sonido, 5, 0.001, 0.02, 1.3);

    ltas().unwrap();
    let avisos_ltas = AVISOS.take();
    assert_eq!(avisos_ltas, [
        (0.0, "PointProcess & Sound: To Ltas...".into()),
        (0.4, "Sound & PointProcess: To Ltas: pulse 2 out of 5".into()),
        (0.6, "Sound & PointProcess: To Ltas: pulse 3 out of 5".into()),
        (0.8, "Sound & PointProcess: To Ltas: pulse 4 out of 5".into()),
        (1.0, String::new()),
    ]);
    armonicos().unwrap();
    let mut avisos_armonicos = avisos_ltas;
    avisos_armonicos[0].1 = "PointProcess & Sound: To LTAS (harmonics)...".into();
    assert_eq!(AVISOS.take(), avisos_armonicos);

    progreso::instala(Some(cancela));
    let error = ltas().unwrap_err();
    assert!(error.0.contains("Interrupted!"));
    assert!(error.0.contains("LTAS analysis not performed"));
    assert_eq!(AVISOS.take(), [
        (0.0, "PointProcess & Sound: To Ltas...".into()),
        (0.4, "Sound & PointProcess: To Ltas: pulse 2 out of 5".into()),
        (1.0, String::new()),
    ]);
    progreso::instala(None);
}
