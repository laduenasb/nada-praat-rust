// SPDX-License-Identifier: GPL-3.0-or-later
//! Compara el HTML del manual entero con el que trae Praat en docs/manual (hecho por Praat 7.0.04).
//! Uso: html <docs/manual> [salidas.txt]; las salidas de los trozos se toman de salidas.txt, hecho por Praat.exe (pruebas/trozos.py).
use praat_manual::{ManPage::*, ManPages::*, ManPages_toHtml::*};
use std::{collections::HashMap, path::Path};
struct De { pagina: String, salidas: HashMap<String, String>, faltan: usize }
impl Interprete for De {
    fn runDown(&mut self, trozo: usize, _: &str, _: bool, _: Option<&Path>, info: &mut String) -> praat_melder::R<()> {
        match self.salidas.get(&format!("{}\t{trozo}", self.pagina)) { Some(s) => *info += s, None => self.faltan += 1 }
        Ok(())
    }
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let t = std::time::Instant::now();
    let mut m = manualDePraat().unwrap();
    m.muele().unwrap();
    eprintln!("{} páginas, {} avisos, {:?}", m.pages.len(), m.info.len(), t.elapsed());
    for x in &m.info { println!("{x}") }
    let mut de = De { pagina: String::new(), salidas: HashMap::new(), faltan: 0 };
    if let Some(f) = a.get(2) {
        for l in std::fs::read_to_string(f).unwrap().lines() {
            let c: Vec<&str> = l.splitn(3, '\t').collect();
            de.salidas.insert(format!("{}\t{}", c[0], c[1]), c[2].replace("\\n", "\n").replace("\\\\", "\\"));
        }
    }
    let mut hay: Vec<String> = std::fs::read_dir(&a[1]).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).filter(|n| n.ends_with(".html")).collect();
    let (mut iguales, mut con_trozos, mut distintas, mut sin) = (0, 0, vec![], vec![]);
    for i in 0..m.pages.len() {
        let n = nombreHtml(&m.pages[i].title);
        de.pagina = m.pages[i].title.clone();
        de.faltan = 0;
        let trozos = m.pages[i].paragraphs.iter().any(|p| p.tipo == kManPage_type::SCRIPT);
        let s = writePageAsHtml(&mut m, Some(&mut de), None, &n, i).unwrap();
        let Ok(r) = std::fs::read_to_string(Path::new(&a[1]).join(&n)) else { println!("no está: {n}"); continue };
        hay.retain(|x| *x != n);
        if r == s { iguales += 1; con_trozos += trozos as usize } else {
            let corta = |s: &str| s.chars().take(300).collect::<String>();
            if de.faltan > 0 { sin.push(n) } else { 
                println!("{n}: {} y {} líneas", r.lines().count(), s.lines().count());
                for (x, y) in r.lines().zip(s.lines()).filter(|(x, y)| x != y).take(8) { println!("  Praat: {}\n  Rust:  {}", corta(x), corta(y)) }
                distintas.push(n)
             }
        }
    }
    println!("iguales {iguales} ({con_trozos} con trozos), distintas {}, distintas con salidas sin comprobar {}: {sin:?}; HTML de Praat sin página: {hay:?}", distintas.len(), sin.len());
}
