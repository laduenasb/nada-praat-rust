// SPDX-License-Identifier: GPL-3.0-or-later
//! Abre las ventanas de Praat (main/main_Praat.cpp). Copyright (C) 1992-2026 Paul Boersma. Con los editores; lo escrito en la ventana Info sale también por la consola,
//! preferencias sólo con --pref-dir y sin --no-pref-files. Ver PENDIENTE.md.
#[global_allocator]
static ALLOC: praat_melder::alloc::MelderAlloc = praat_melder::alloc::MelderAlloc;

#[cfg(windows)]
fn main() {
    use praat_editores::*;
    use std::io::Write;
    // Para las pruebas: el motivo de un cierre, a un archivo.
    if let Some(f) = std::env::var_os("NADA_PANICO") {
        std::panic::set_hook(Box::new(move |i| { let _ = std::fs::OpenOptions::new().create(true).append(true).open(&f).and_then(|mut o| writeln!(o, "{i}\n{}", std::backtrace::Backtrace::force_capture())); }))
    }
    // Los guiones gastan más pila que la del hilo principal de Windows.
    let _ = std::thread::Builder::new().stack_size(256 << 20).spawn(|| {
        GuiWin_winMain();
        GuiWin_initialize1("Praat");
        GuiWin_initialize2();
        Conector::new(|s: Option<&str>| { let mut o = std::io::stdout(); let _ = match s { Some(s) => o.write_all(s.as_bytes()), None => o.flush() }; }).instala();
        ordenes::instala();
        if std::env::var_os("NADA_SIN_AUDIO").is_none() {
            waveout::instala();
        }
        praat_init(false);
        praat_uvafon_init();
        let args: Vec<String> = std::env::args().skip(1).collect();
        if let Err(e) = preferencias::instala(&args) { eprintln!("Preferences: {e}"); }
        praat_run(preferencias::lee_botones);
        GuiMainLoop()
    }).expect("sin hilo").join();
}
#[cfg(not(windows))]
fn main() {}
