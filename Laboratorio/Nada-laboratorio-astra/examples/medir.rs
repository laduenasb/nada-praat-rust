use nada_voz::*;
fn main(){
    let fs:f64=std::env::args().nth(1).unwrap().parse().unwrap();
    let raw=std::fs::read("senal.wav").unwrap();
    let x:Vec<f32>=raw[44..].chunks_exact(2)
        .map(|p|i16::from_le_bytes([p[0],p[1]]) as f32/32768.).collect();
    let a=Ajustes::default();
    let now=std::time::Instant::now();
    let i=informe(&x,fs,0.,x.len() as f64/fs,&a);
    eprintln!("{} s a {} Hz, {} hilos disponibles, informe {:?}",i.duracion,fs,std::thread::available_parallelism().unwrap(),now.elapsed());
    let c=altura(&x,fs,&a);
    if i.duracion >= 59. {
        std::hint::black_box(intensidad(&x,fs,a.f0_min));
        std::hint::black_box(formantes(&x,fs,&a));
        std::hint::black_box(pulsos(&x,fs,&c));
        std::hint::black_box(espectrograma(&x,fs,0.,i.duracion,1200,512,5000.,5.));
        std::hint::black_box(espectro_medio(&x,fs,0.,i.duracion,100.));
        eprintln!("Todas las funciones, incluido informe: {:?}",now.elapsed());
    }
    println!("{} {} {} {} {} {} {} {} {} {} {} {} {}",i.f0_mediana,i.intensidad_media,c.v[50],c.v[150],i.hnr,i.f[0],i.f[1],i.f[2],i.f[3],i.jitter_local,i.jitter_rap,i.shimmer_local,i.shimmer_apq3);
}

