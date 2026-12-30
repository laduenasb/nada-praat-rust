// SPDX-License-Identifier: GPL-3.0-or-later
// Prueba de dwtools/Sound_extensions.cpp (David Weenink y Paul Boersma).
fn main(){
    let data=std::fs::read(std::env::args_os().nth(1).unwrap()).unwrap();

    match praat_audio::read_vorbis_file(&data,|s|eprintln!("{s}")){
        Ok((i,pcm))=>{
            println!("{} {} {}",i.channels,i.samples,i.rate);
            if std::env::args().nth(2).is_some_and(|s|s.starts_with("tramo")){
                for ch in &pcm {
                    for k in 0..3 {
                        let start=(i.samples-4096)*k/2;
                        for x in &ch[start..start+4096] {println!("{:016x}",x.to_bits())}
                    }
                }
            } else if std::env::args_os().nth(2).is_some(){
                for x in pcm.iter().flatten(){println!("{:016x}",x.to_bits())}
            }
        }
        Err(e)=>{eprintln!("{e}");std::process::exit(1)}
    }
}
