// Praat 7.0.04 fon/Sound.cpp, Paul Boersma. GPL-3.0-or-later
use praat_voz::SpeechSynthesizer;
fn main() -> Result<(),String> {
    let a:Vec<_>=std::env::args().collect();
    let mut ss=SpeechSynthesizer::crear(&a[1],&a[2])?;
    let ppm=a.get(6).map_or(175.,|x|x.parse().unwrap());
    ss.salida(a[3].parse().unwrap(),0.01,1.,1.,ppm,1);
    let (s,_)=ss.sonido_sordas(&a[4],a[5]=="1")?;
    for x in [s.dx,s.x1,s.xmax].into_iter().chain(s.muestras) {
        println!("{:016x}",x.to_bits());
    }
    Ok(())
}
