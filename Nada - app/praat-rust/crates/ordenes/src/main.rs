// SPDX-License-Identifier: GPL-3.0-or-later
//! `praat-rust guion.praat argumentos…`: como `Praat --run`, con la lista de objetos y las órdenes. Con --FULL-TRUST, el guion puede escribir archivos y lanzar programas.
//! PRAAT_PNG=archivo.png: guarda allí el dibujo al acabar (para las pruebas).
//! PRAAT_PRAPIC=archivo.prapic: guarda allí la grabación de lo dibujado si el guion acaba bien.
//! PRAAT_ORDENES=archivo: anexa allí las funciones de orden usadas (para las pruebas).
use praat_interprete::Praat;
use praat_ordenes::anfitrion::Ventana;
use std::{io::Write, rc::Rc};

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut confia = false;
    while args.first().is_some_and(|a| a.starts_with("--")) {
        match args.remove(0).as_str() { "--FULL-TRUST" => confia = true, "--run" | "--utf8" | "--no-pref-files" | "--no-plugins" => {}
            // Los hilos aún no han empezado.
            a if a.starts_with("--pref-dir=") => unsafe { std::env::set_var("PRAAT_PREFERENCIAS", &a[11..]) },
            a => { eprintln!("Unrecognized command line option {a}"); std::process::exit(2); } }
    }
    if args.is_empty() { eprintln!("Uso: praat-rust [--FULL-TRUST] guion.praat [argumentos…]"); std::process::exit(2); }
    let guion = args.remove(0);
    // La recursión de runScript y evaluate gasta más pila que la del hilo principal de Windows.
    let r = std::thread::Builder::new().stack_size(256 << 20).spawn(move || {
        let v = Rc::new(Ventana::new());
        let r = Praat::new(v.clone()).praat_executeScriptFromCommandLine(&guion, &args, confia);
        let _ = std::io::stdout().flush();
        v.apunta_usadas();
        if let Some(f) = std::env::var_os("PRAAT_PNG") { std::fs::write(f, v.dibujo.borrow().picture.Picture_writeToPngFile_300().expect("PNG")).expect("PNG"); }
        if let (Some(f), Ok(())) = (std::env::var_os("PRAAT_PRAPIC"), &r) { std::fs::write(f, v.dibujo.borrow().picture.Picture_writeToPraatPictureFile().expect("prapic")).expect("prapic"); }
        r.map_err(|e| eprintln!("{}{}\nPraat: script command <<{guion}>> not completed.\n", if e.0.starts_with("Crashing bug") { "" } else { "Error: " }, e.0)).is_ok()
    }).expect("sin hilo").join();
    if !matches!(r, Ok(true)) { std::process::exit(255); }
}
