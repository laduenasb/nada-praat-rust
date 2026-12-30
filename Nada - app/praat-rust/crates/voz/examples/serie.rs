// Praat 7.0.04 dwtools/SpeechSynthesizer.cpp, David Weenink y Paul Boersma.
// SPDX-License-Identifier: GPL-3.0-or-later
use praat_voz::{Sesion,SpeechSynthesizer};
use std::io::{self,BufRead};
fn main()->Result<(),String>{
    let mut sesion=Sesion::default();
    sesion.semilla=std::env::args().nth(1).map(|s|s.parse().unwrap());
    for linea in io::stdin().lock().lines().map_while(Result::ok) {
        let a:Vec<_>=linea.split('\t').collect();
        let mut ss=SpeechSynthesizer::crear(a[0],a[1])?;
        ss.salida(22050.,0.01,a[2].parse().unwrap(),a[3].parse().unwrap(),a[4].parse().unwrap(),1);
        let (sonido,_)=ss.sonido(&mut sesion,a[5],a[6]=="1")?;
        println!("#{}",sonido.muestras.len());
        for x in sonido.muestras {println!("{:016x}",x.to_bits());}
    }
    Ok(())
}
