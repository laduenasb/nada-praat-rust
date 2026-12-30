// SPDX-License-Identifier: GPL-3.0-or-later
//! Compara el HTML del manual entero, con los trozos de guion ejecutados aquí, con el que trae Praat en docs/manual (hecho por Praat 7.0.04).
//! Uso: manual_html <docs/manual> [carpeta para los PNG de los trozos] [-t título]
use praat_manual::{ManPage::*, ManPages::*, ManPages_toHtml::*};
use praat_ordenes::manual::*;
use std::path::Path;
fn main() {
    // La pila, como en praat-rust.
    std::thread::Builder::new().stack_size(256 << 20).spawn(todo).unwrap().join().unwrap()
}
fn todo() {
    let mut a: Vec<String> = std::env::args().skip(1).collect();
    let solo = a.iter().position(|x| x == "-t").map(|i| { let t = a.remove(i + 1); a.remove(i); t });
    let mut m = manualDePraat().unwrap();
    m.muele().unwrap();
    let mut t = Trozos::new();
    let (mut iguales, mut con_trozos, mut trozos, mut distintas) = (0, 0, 0, 0);
    for i in 0..m.pages.len() {
        if solo.as_ref().is_some_and(|x| *x != m.pages[i].title) { continue }
        let n = nombreHtml(&m.pages[i].title);
        let hay = m.pages[i].paragraphs.iter().filter(|p| p.tipo == kManPage_type::SCRIPT).count();
        trozos += hay;
        t.pagina(&m.pages[i]);
        let reloj = std::time::Instant::now();
        let s = match a.get(1) {
            Some(c) => { let mut f = Figuras { carpeta: Path::new(c), dibujos: t.dibujos.clone() }; writePageAsHtml(&mut m, Some(&mut t), Some(&mut f), &n, i) }
            None => writePageAsHtml(&mut m, Some(&mut t), None, &n, i),
        }.unwrap();
        if reloj.elapsed().as_secs() > 5 { println!("{n}: {:?}", reloj.elapsed()) }
        let Ok(r) = std::fs::read_to_string(Path::new(&a[0]).join(&n)) else { println!("no está: {n}"); continue };
        if r == s { iguales += 1; con_trozos += (hay > 0) as usize; continue }
        distintas += 1;
        println!("{n}: {} y {} líneas", r.lines().count(), s.lines().count());
        for (x, y) in r.lines().zip(s.lines()).filter(|(x, y)| x != y).take(6) { println!("  Praat: {}\n  Rust:  {}", x.chars().take(200).collect::<String>(), y.chars().take(200).collect::<String>()) }
    }
    for x in &m.avisos { println!("aviso: {x}") }
    println!("iguales {iguales} ({con_trozos} con trozos), distintas {distintas}; {trozos} trozos");
}
