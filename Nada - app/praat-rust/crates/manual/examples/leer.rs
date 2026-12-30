// SPDX-License-Identifier: GPL-3.0-or-later
//! Lee cada `<carpeta>/N/a.ManPages` y escribe N, los avisos y el error, si lo hay. Para pruebas/leer.py.
fn main() {
    let d = std::env::args().nth(1).unwrap();
    for n in 0.. {
        let f = std::path::Path::new(&d).join(n.to_string()).join("a.ManPages");
        if !f.exists() { break }
        let (avisos, e) = praat_manual::ManPages::lee_con_avisos(&f);
        println!("#{n}");
        for a in avisos { println!("Warning: {a}") }
        if let Err(e) = e { println!("Error: {}", e.0) }
    }
}
