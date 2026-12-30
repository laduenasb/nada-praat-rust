// Praat 7.0.04, dwtools/SpeechSynthesizer.cpp y praat_David_init.cpp
// Copyright (C) 1993-2026 David Weenink, 2012,2013,2015-2026 Paul Boersma
// SPDX-License-Identifier: GPL-3.0-or-later
use praat_voz::{CATALOGO,SpeechSynthesizer};
use std::io::{self,BufRead};
fn main(){
    for l in io::stdin().lock().lines().map_while(Result::ok){
        let v:Vec<_>=l.split('\t').collect();
        match v[0]{
            "idiomas"=>for p in &CATALOGO.idiomas{println!("{}\t{}\t{}",p.nombre,p.codigo,p.indice)},
            "voces"=>for p in &CATALOGO.voces{println!("{}\t{}\t{}\t{}\t{}\t{}",p.nombre,p.genero,p.edad,p.variante,p.codigo,p.indice)},
            _=>{
                let mut s=SpeechSynthesizer::crear(v[1],v[2]).unwrap();
                if v.len()>3{
                    let x=|i:usize|v[i].parse::<f64>().unwrap();
                    s.entrada(x(3) as i32,1);
                    s.salida(x(4),x(5).max(0.),x(6),x(7),x(8),x(9) as i32);
                    s.estimar(x(10)!=0.);
                }
                print!("{}",s.info());
            }
        }
    }
}
