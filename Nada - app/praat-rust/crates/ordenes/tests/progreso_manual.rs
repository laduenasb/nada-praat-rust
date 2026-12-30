// SPDX-License-Identifier: GPL-3.0-or-later
use praat_manual::ManPage::Interprete;
use praat_melder::progreso;
use praat_ordenes::manual::Trozos;
use std::cell::Cell;

thread_local! { static CUENTA: Cell<usize> = const { Cell::new(0) }; }

#[test]
fn el_manual_silencia_ambos_dialogos_solo_durante_el_trozo() {
    let mut t = Trozos::new();
    t.empieza();
    let cuenta = |_: f64, _: &str| { CUENTA.set(CUENTA.get() + 1); Ok(()) };
    progreso::instala(Some(cuenta));
    progreso::instala_monitor(Some(cuenta));
    let mut info = String::new();
    t.runDown(0, concat!(
        "s = Create Sound from formula: \"onda\", 1, 0, 0.2, 10000, ~ sin(2*pi*180*x)\n",
        "To Pitch: 0.01, 75, 600\n",
        "selectObject: s\n",
        "To Harmonicity (gne): 500, 800, 1000, 100\n",
        "writeInfoLine: \"analizado\"\n",
    ), false, None, &mut info).unwrap();
    assert!(info.contains("analizado"));
    assert_eq!(CUENTA.get(), 0);
    assert!(t.runDown(1, "assert 0\n", true, None, &mut info).is_err());
    t.acaba();
    progreso::avisa(0.5, "prueba").unwrap();
    progreso::Monitor::avisa(0.5, "prueba").unwrap();
    assert_eq!(CUENTA.get(), 2);
    progreso::instala(None);
    progreso::instala_monitor(None);
}
