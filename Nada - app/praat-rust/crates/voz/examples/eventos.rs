// Praat 7.0.04, dwtools/SpeechSynthesizer.cpp y praat_David_init.cpp
// Copyright (C) 1993-2026 David Weenink, 2012,2013,2015-2026 Paul Boersma
// SPDX-License-Identifier: GPL-3.0-or-later
use praat_voz::textgrid::{Evento,fonemas_de_eventos,textgrid_de_sonido};
use std::io::{self,BufRead};

fn main() -> Result<(),String> {
    let mut entrada = io::stdin().lock().lines().map_while(Result::ok);
    let texto = entrada.next().unwrap();
    let mut eventos = Vec::new();
    let mut n = 0;
    for linea in entrada {
        if let Some(m) = linea.strip_prefix('#') {
            n = m.parse::<usize>().unwrap();
            break;
        }
        let mut c = linea.split('\t');
        eventos.push(Evento {
            tipo:c.next().unwrap().parse().unwrap(),
            posicion:c.next().unwrap().parse().unwrap(),
            ms:c.next().unwrap().parse().unwrap(),
            id:c.next().unwrap().to_string(),
            longitud:0, muestra:0, unico:0,
        });
    }
    let resultado = |espacios| fonemas_de_eventos(&eventos,&texto,n,22050.,espacios);
    println!("{}\t{}",resultado(false)?,resultado(true)?);
    let duracion = n as f64 * (1./22050.);
    let tg = textgrid_de_sonido(&eventos,&texto,duracion)?;
    for (k,capa) in tg.iter().enumerate() {
        for t in capa {
            println!("{}\t{}\t{}\t{}", k+1,t.xmin,t.xmax,t.texto);
        }
    }
    Ok(())
}
