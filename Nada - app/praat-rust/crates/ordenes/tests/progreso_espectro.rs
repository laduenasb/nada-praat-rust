// SPDX-License-Identifier: GPL-3.0-or-later
use praat_melder::{progreso, R};
use praat_ordenes::{alg::Spectrum_unwrap, dw::Sound_to_SPINET, fon::*};
use std::cell::RefCell;

thread_local! {
    static AVISOS: RefCell<Vec<(f64, String)>> = RefCell::default();
}

fn recibe(f: f64, t: &str) -> R<()> {
    AVISOS.with(|v| v.borrow_mut().push((f, t.to_owned())));
    Ok(())
}

fn comprueba(titulo: &str, inicio: &str, calcula: impl Fn() -> R<()>) {
    progreso::instala(Some(|f, t| {
        recibe(f, t)?;
        if f > 0.0 && f < 1.0 { return praat_melder::throw("Interrupted!") }
        Ok(())
    }));
    let error = calcula().unwrap_err();
    assert!(error.0.contains("Interrupted!"), "{}", error.0);
    let v = AVISOS.take();
    assert_eq!(v.len(), 3);
    assert_eq!(v[0], (0.0, titulo.to_owned()));
    assert!(v[1].1.starts_with(inicio), "{}", v[1].1);
    assert_eq!(v[2], (1.0, String::new()));
    progreso::sin_progreso(&calcula).unwrap();
    assert!(AVISOS.take().is_empty());
    progreso::instala(Some(recibe));
    calcula().unwrap();
    let v = AVISOS.take();
    assert!(v.len() > 3);
    assert!(v.windows(2).all(|ab| ab[0].0 <= ab[1].0));
    assert_eq!(v.last(), Some(&(1.0, String::new())));
    progreso::instala(None);
}

#[test]
fn espectro_bandas_y_filtros_gamma() {
    let mut s = Sound_createSimple(1, 0.064, 8000.0).unwrap();
    for (i, x) in s.z.row_mut(1).iter_mut().enumerate() {
        *x = ((i * 19 % 67) as f64 - 33.0) / 64.0;
    }
    let espectro = Sound_to_Spectrum(&s, true).unwrap();
    comprueba("Spectrum: Unwrap phase...", "2 unwrapped phases from 257.",
        || Spectrum_unwrap(&espectro).map(drop));
    comprueba("Sound: Deepen band modulation...", "Band: 100 ... ",
        || Sound_deepenBandModulation(&s, 10.0, 100.0, 1200.0, 3.0, 30.0, 50.0).map(drop));
    comprueba("Sound to SPINET...", "SPINET: filter 1 from 4.",
        || Sound_to_SPINET(&s, 0.01, 0.02, 100.0, 2000.0, 4, 0.4, 0.6).map(drop));
}
