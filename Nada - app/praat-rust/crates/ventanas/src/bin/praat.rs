// SPDX-License-Identifier: GPL-3.0-or-later
//! Abre las ventanas de Praat (main/main_Praat.cpp). Copyright (C) 1992-2026 Paul Boersma. Lo escrito en la ventana Info sale por la consola,
//! no se leen argumentos y al salir no se guarda nada: ver PENDIENTE.md.
#[global_allocator]
static ALLOC: praat_melder::alloc::MelderAlloc = praat_melder::alloc::MelderAlloc;

#[cfg(windows)]
fn main() {
    use praat_ventanas::*;
    use std::io::Write;
    // Los guiones gastan más pila que la del hilo principal de Windows.
    let _ = std::thread::Builder::new().stack_size(256 << 20).spawn(|| {
        GuiWin_winMain();
        GuiWin_initialize1("Praat");
        GuiWin_initialize2();
        Conector::new(|s| { let mut o = std::io::stdout(); let _ = match s { Some(s) => o.write_all(s.as_bytes()), None => o.flush() }; }).instala();
        praat_init(false);
        praat_uvafon_init();
        praat_ordenes::estadisticas::praat_statistics_prefsChanged(Default::default(), false);
        praat_run(|| ());
        GuiMainLoop()
    }).expect("sin hilo").join();
}
#[cfg(not(windows))]
fn main() {}
