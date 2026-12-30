// SPDX-License-Identifier: GPL-3.0-or-later
// dwtools/Sound_extensions.cpp, David Weenink y Paul Boersma.
fn main(){
    let d=std::fs::read(std::env::args_os().nth(1).unwrap()).unwrap();
    assert_eq!(praat_audio::recognize_ogg(&d),Some(praat_audio::OggCodec::Opus));
    if std::env::args_os().nth(2).is_some() {
        if let Err(e)=read(&d){eprintln!("{e}");std::process::exit(1)}
        return
    }
    match praat_audio::check_opus_file(&d){
        Ok(file)=>{let (ch,n,hz)=file.sound_dimensions();println!("{ch} {n} {hz}");}
        Err(e)=>{eprintln!("{e}");std::process::exit(1)}
    }
}

fn read(data:&[u8])->Result<(),praat_melder::MelderError>{
    use praat_algoritmos::fon::{Sound_create,Sound_resample};
    let (file,pcm)=praat_audio::read_opus_48000(data)?;
    let (ch,_,rate)=file.sound_dimensions();
    let dx=1./48000.;
    let mut sound=Sound_create(ch as _,0.,file.samples as f64*dx,file.samples as _,dx,0.5*dx);
    for (i,row) in pcm.iter().enumerate(){sound.z.row_mut(i+1).copy_from_slice(row);}
    if rate!=48000 {sound=Sound_resample(&sound,rate as f64,50)?;}
    println!("{ch} {} {rate}",sound.nx);
    for c in 1..=ch {for x in sound.z.row(c){println!("{:016x}",x.to_bits());}}
    Ok(())
}
