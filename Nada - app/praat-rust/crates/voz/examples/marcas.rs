// Praat 7.0.04 dwtools/SpeechSynthesizer.cpp, David Weenink y Paul Boersma.
// SPDX-License-Identifier: GPL-3.0-or-later
use praat_voz::{SpeechSynthesizer,textgrid};
fn main() -> Result<(),String> {
    let a:Vec<_>=std::env::args().collect();
    let mut ss=SpeechSynthesizer::crear(&a[1],&a[2])?;
    ss.salida(22050.,a[4].parse().unwrap(),1.,1.,a[5].parse().unwrap(),if a[6]=="IPA" {2} else {1});
    let texto=&a[3];
    let mut sesion=praat_voz::Sesion::default();
    for sep in [false,true] {
        println!("{}",ss.fonemas(&mut sesion,texto,sep)?);
    }
    let (sonido,eventos)=ss.generar(&mut sesion,texto)?;
    let tg=textgrid::textgrid_de_sonido(&eventos,texto,sonido.xmax)?;
    for e in eventos {
        println!("{}\t{}\t{}\t{}\t{}\t{}\t{}",e.tipo,e.posicion,e.longitud,e.ms,e.muestra,e.unico,e.id);
    }
    println!("#{}",sonido.muestras.len());
    for (i,capa) in tg.iter().enumerate() {
        for x in capa { println!("{}\t{}\t{}\t{}",i+1,x.xmin,x.xmax,x.texto); }
    }
    Ok(())
}
