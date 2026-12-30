// SPDX-License-Identifier: GPL-3.0-or-later
//! Para pruebas/sintesis.py: un caso por línea de la entrada (campos con tabulador), en un solo proceso, como el guion de Praat.
//! Campos: segundo, idioma, voz, fonemas, entrada, salida, hz, pausa, tono, rango, ppm, texto (con \n y \t escritos así).
use std::io::{Read, Write};
fn main() {
    let mut s = String::new(); std::io::stdin().read_to_string(&mut s).unwrap();
    let mut o = std::io::BufWriter::new(std::io::stdout().lock());
    for l in s.lines() {
        let c: Vec<&str> = l.split('\t').collect(); let n = |i: usize| c[i].parse::<f64>().unwrap();
        let mut me = praat_voz::SpeechSynthesizer::crear(c[1], c[2]).unwrap(); me.conjunto(c[3]).unwrap();
        me.entrada(n(4) as i32, 1); me.salida(n(6), n(7), n(8), n(9), n(10), n(5) as i32);
        let mut se = praat_voz::Sesion::default(); se.semilla = Some(c[0].parse().unwrap());
        let t = c[11].replace("\\n", "\n").replace("\\t", "\t");
        match me.sonido(&mut se, &t, true) {
            Ok((s, tg)) => {
                write!(o, "§§{}", s.muestras.len()).unwrap();
                for v in &s.muestras { write!(o, " {}", praat_melder::ftoa::double(*v)).unwrap() }
                for (k, capa) in tg.unwrap().iter().enumerate() { for i in capa { write!(o, "@{} {} {} {}", k + 1, praat_melder::ftoa::double(i.xmin), praat_melder::ftoa::double(i.xmax), i.texto).unwrap() } }
                let f = me.fonemas(&mut se, &t, true); writeln!(o, "@@{}", f.unwrap_or_else(|e| e)).unwrap();
            }
            Err(e) => writeln!(o, "§§ERROR {e}").unwrap(),
        }
    }
    if let Some(f) = std::env::var_os("VOZ_HUELLA") {
        let mut f = std::fs::OpenOptions::new().append(true).create(true).open(f).unwrap();
        for x in praat_voz::espeak_ng::apoyo::HUELLA.lock().unwrap().iter() { writeln!(f, "{x}").unwrap() }
    }
}
