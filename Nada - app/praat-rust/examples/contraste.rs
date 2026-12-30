use nada_praat::*;
fn main(){
 let args:Vec<_>=std::env::args().collect();
 let fs:f64=args[2].parse().unwrap();
 let channels:usize=args[3].parse().unwrap();
 let pcm=std::fs::read(&args[1]).unwrap();
 let mut z=vec![vec![];channels];
 for(i,a) in pcm.chunks_exact(2).enumerate(){z[i%channels].push(i16::from_le_bytes([a[0],a[1]]) as f64/32768.0)}
 let planes:Vec<_>=z.iter().map(|v|v.as_slice()).collect();
 let sound=Sound::new(&planes,fs).unwrap();
 if args.len()>7{
    let s=spectrogram::sound_to_spectrogram_e(&sound,0.005,5000.,0.002,20.,&args[7],8.,8.).unwrap();
    println!("{} {} {} {} {} {}",s.nt,s.nf,s.x1,s.dx,s.y1,s.dy);
    for t in 0..s.nt{for f in 0..s.nf{println!("{}",s.power[t*s.nf+f]);}}
    return
 }
 let tier=sound_to_intensity_tier(&sound,args[4].parse().unwrap(),args[5].parse().unwrap(),args[6]=="yes").unwrap();
 for(t,v)in tier.points{println!("{t} {v}")}
}
