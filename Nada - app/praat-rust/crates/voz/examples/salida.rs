// Praat 7.0.04, dwtools/SpeechSynthesizer.cpp y praat_David_init.cpp
// Copyright (C) 1993-2026 David Weenink, 2012,2013,2015-2026 Paul Boersma
// SPDX-License-Identifier: GPL-3.0-or-later
use praat_voz::salida::{concatenar,buffer_to_sound};
use std::io::{self,BufRead};

fn main() {
    for l in io::stdin().lock().lines().map_while(Result::ok) {
        let mut campos = l.split('\t');
        if campos.next() == Some("pcm") {
            let pcm: Vec<i16> = campos.map(|x| x.parse().unwrap()).collect();
            let s = buffer_to_sound(&pcm,22050.);
            for x in [s.dx,s.x1,s.xmax].into_iter().chain(s.muestras) {
                print!("{:016x} ",x.to_bits());
            }
            println!();
        } else {
            let etiquetas: Vec<_> = campos.collect();
            println!("{}\t{}",concatenar(&etiquetas,false).unwrap(),
                              concatenar(&etiquetas,true).unwrap());
        }
    }
}
