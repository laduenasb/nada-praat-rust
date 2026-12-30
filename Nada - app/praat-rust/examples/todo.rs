// SPDX-License-Identifier: GPL-3.0-or-later
// Mide un WAV PCM16 con todas las rutinas traducidas y escribe el mismo JSON que pruebas/todo.praat.
use nada_praat::{*,cepstrum::*,num::*,periodic::*,pitch::{self,Settings},point_process,shimmer};
use serde_json::{json,Value};

fn main(){
    let a:Vec<String>=std::env::args().collect();
    let b=std::fs::read(&a[1]).unwrap();
    let u16_=|i:usize|u16::from_le_bytes(b[i..i+2].try_into().unwrap());
    let u32_=|i:usize|u32::from_le_bytes(b[i..i+4].try_into().unwrap());
    let (mut i,mut fs,mut channels,mut pcm)=(12,0,0,&b[..0]);
    while i+8<=b.len() {
        let n=u32_(i+4) as usize;
        match &b[i..i+4] {
            b"fmt "=>{assert_eq!((u16_(i+8),u16_(i+22)),(1,16));channels=u16_(i+10) as usize;fs=u32_(i+12)}
            b"data"=>pcm=&b[i+8..(i+8+n).min(b.len())],
            _=>{}
        }
        i+=8+n+n%2;
    }
    let x:Vec<f64>=pcm.chunks_exact(2).map(|v|i16::from_le_bytes([v[0],v[1]]) as f64/32768.0).collect();
    let z:Vec<Vec<f64>>=(0..channels).map(|c|x.iter().skip(c).step_by(channels).copied().collect()).collect();
    let refs:Vec<&[f64]>=z.iter().map(|v|&v[..]).collect();
    let s=Sound::new(&refs,fs as f64).unwrap();
    let clock=std::time::Instant::now();
    let series=|p:&pitch::Pitch|json!({"t0":p.grid.x1,"dt":p.grid.dx,"v":(1..=p.frames.len() as isize).map(|i|Some(p.value(i)).filter(|v|!v.is_nan())).collect::<Vec<_>>()});
    let hnr=|h:pitch::Harmonicity|json!({"t0":h.grid.x1,"dt":h.grid.dx,"v":h.values});
    let mut out=serde_json::Map::new();
    let mut laps=Vec::new();
    let mut put=|k:&str,v:Value|{laps.push(format!("{k} {:.2}",clock.elapsed().as_secs_f64()));out.insert(k.into(),v);};
    put("pitch_ac",series(&pitch::raw_ac(&s,Settings::raw()).unwrap()));
    let cc=pitch::raw_cc(&s,Settings::raw()).unwrap();
    put("pitch_cc",series(&cc));
    put("pitch_acf",series(&pitch::filtered_ac(&s,Settings::filtered(),0.03).unwrap()));
    put("pitch_ccf",series(&pitch::filtered_cc(&s,Settings::filtered(),0.03).unwrap()));
    put("pitch_shs",series(&pitch2::sound_to_pitch_shs(&s,&Default::default()).unwrap()));
    put("pitch_shs2",series(&pitch2::sound_to_pitch_shs(&s,&pitch2::ShsSettings{floor:70.,max_candidates:4,maximum_frequency:2500.,subharmonics:10,compression:0.9,ceiling:900.,points_per_octave:60,..Default::default()}).unwrap()));
    put("pitch_spinet",series(&pitch2::sound_to_pitch_spinet(&s,0.01,0.04,70.,5000.,80,500.,15).unwrap()));
    let v=sound_to_intensity(&s,75.,0.,true).unwrap();
    put("intensidad",json!({"t0":v.x1,"dt":v.dx,"v":v.values}));
    let f=formant::sound_to_formant_burg(&s,&formant::Settings{ceiling:5000.,..Default::default()}).unwrap();
    put("formantes",json!({"t0":f.grid.x1,"dt":f.grid.dx,"f":f.frames.iter().map(|f|f.iter().map(|p|[p.frequency,p.bandwidth]).collect::<Vec<_>>()).collect::<Vec<_>>()}));
    put("hnr_cc",hnr(pitch::harmonicity_cc(&s,0.01,75.,0.1,1.0).unwrap()));
    put("hnr_ac",hnr(pitch::harmonicity_ac(&s,0.01,75.,0.1,4.5).unwrap()));
    let p=sound_pitch_to_point_process_cc(&s,&cc).unwrap();
    put("pulsos",json!(p.times()));
    let q=point_process::Query{tmin:0.,tmax:0.,pmin:0.0001,pmax:0.02,maximum_period_factor:1.3};
    put("jitter",json!({"local":p.jitter_local(&q),"local_abs":p.jitter_local_absolute(&q),"rap":p.jitter_rap(&q),"ppq5":p.jitter_ppq5(&q),"ddp":p.jitter_ddp(&q)}));
    let tier=point_process_sound_to_amplitude_tier(&p,&s,0.0001,0.02,1.3).unwrap();
    let q=shimmer::Query{pmin:0.0001,pmax:0.02,maximum_amplitude_factor:1.6};
    put("shimmer",json!({"local":tier.shimmer_local(&q).value,"local_db":tier.shimmer_local_db(&q).value,"apq3":tier.shimmer_apq3(&q).value,
        "apq5":tier.shimmer_apq5(&q).value,"apq11":tier.shimmer_apq11(&q).value,"dda":tier.shimmer_dda(&q).value}));
    let e=sound_to_spectrum(&s,true);
    put("espectro",json!({"cog":e.centre_of_gravity(2.),"sd":e.standard_deviation(2.),"skew":e.skewness(2.),"kurt":e.kurtosis(2.)}));
    let c=sound_to_power_cepstrogram(&s,60.,0.002,5000.,50.).unwrap();
    let d=CppsSettings{subtract_trend:false,time_window:0.01,quefrency_window:0.001,..Default::default()};
    let fit=|fit|c.cpps(&CppsSettings{fit,..d}).unwrap();
    put("cpps",json!({"robusto":fit(Fit::TheilIncomplete),"siegel":fit(Fit::Siegel),
        "cuadrados":c.cpps(&CppsSettings{fit:Fit::LeastSquares,trend:Trend::ExponentialDecay,qmax:0.05,..Default::default()}).unwrap()}));
    std::fs::write(&a[2],Value::Object(out).to_string()).unwrap();
    eprintln!("{}",laps.join(" | "));
}
