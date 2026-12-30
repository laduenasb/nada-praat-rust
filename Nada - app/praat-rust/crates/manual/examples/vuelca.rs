// SPDX-License-Identifier: GPL-3.0-or-later
//! Vuelca el manual para comprobarlo. Uso: vuelca titulos | trozos | ayudas | busca <texto>
//! trozos: página, índice del párrafo y programa, con \n y \t escapados.
use praat_manual::{ayuda, ManPage::*, ManPages::*, Manual::busca};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mut m = manualDePraat().unwrap();
    m.muele().unwrap();
    let e = |s: &str| s.replace('\\', "\\\\").replace('\n', "\\n").replace('\t', "\\t");
    match &*a[1] {
        "titulos" => for p in &m.pages { println!("{}", p.title) },
        "trozos" => for p in &m.pages { for (i, q) in p.paragraphs.iter().enumerate() { if q.tipo == kManPage_type::SCRIPT { println!("{}\t{i}\t{}\t{}", p.title, q.height, e(&programa(p, i))) } } },
        "ayudas" => for (o, t) in ayuda::todas() { println!("{o}\t{t}") },
        "busca" => for i in busca(&m, &a[2]) { println!("{}", m.pages[i].title) },
        x => panic!("{x}"),
    }
}
