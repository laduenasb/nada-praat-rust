// SPDX-License-Identifier: GPL-3.0-or-later
// Direct Rust translation, 2026-12-25, from praat/praat 8909a1f7e79738ce815e0171ad3685bdfc9f5ef7.
// Sound_to_Intensity.cpp (c) 1992-2012,2014-2020,2023 Paul Boersma
// Sampled.cpp (c) 1992-2005,2007,2008,2011,2012,2014-2021,2023-2025 Paul Boersma
// NUMspecfunc.cpp (c) 1992-2008,2011,2012,2014,2015,2017,2018,2025 Paul Boersma
// IntensityTier.cpp (c) 1992-2005,2007,2008,2010-2012,2015-2018,2020-2022,2024 Paul Boersma
// RealTier.cpp (c) 1992-2012,2014-2026 Paul Boersma. See COPYING.
use std::f64::consts::PI;
pub mod cepstrum;
pub mod formant;
pub mod num;
pub mod periodic;
pub mod pitch;
pub mod pitch2;
pub mod pitchtier;
pub mod point_process;
pub mod pulsos;
pub mod shimmer;
pub mod spectrogram;
pub mod spectrum;
pub mod voz;

pub struct Sound<'a>{
    pub xmin:f64,pub xmax:f64,pub dx:f64,pub x1:f64,
    z:&'a [&'a [f64]],nx:usize,
}
impl<'a> Sound<'a>{
    pub fn new(z:&'a [&'a [f64]],fs:f64)->Result<Self,&'static str>{
        let nx=z.first().ok_or("Faltan canales")?.len();
        if nx==0 || !fs.is_finite() || fs<=0. || z.iter().any(|ch|ch.len()!=nx || !ch.iter().all(|v|v.is_finite())){
            return Err("Sonido no válido")
        }
        Ok(Self{xmin:0.,xmax:nx as f64/fs,dx:1./fs,x1:0.5/fs,z,nx})
    }
}
pub struct Intensity{
    pub xmin:f64,pub xmax:f64,pub x1:f64,pub dx:f64,pub values:Vec<f64>
}
pub struct IntensityTier{
    pub xmin:f64,pub xmax:f64,pub points:Vec<(f64,f64)>
}

// melder/NUMspecfunc.cpp, NUMbessel_i0_f
fn num_bessel_i0_f(x:f64)->f64{
    if x<0. {return num_bessel_i0_f(-x)}
    if x<3.75{
        let mut t=x/3.75;
        t*=t;
        return 1.0+t*(3.5156229+t*(3.0899424+t*(1.2067492+
            t*(0.2659732+t*(0.0360768+t*0.0045813)))))
    }
    let t=3.75/x;
    x.exp()/x.sqrt()*(0.39894228+t*(0.01328592+t*(0.00225319+
        t*(-0.00157565+t*(0.00916281+t*(-0.02057706+
        t*(0.02635537+t*(-0.01647633+t*0.00392377))))))))
}

// fon/Sampled.cpp, Sampled_shortTermAnalysis
fn short_term_analysis(sound:&Sound,window_duration:f64,time_step:f64)->Result<(usize,f64),&'static str>{
    let duration=sound.dx*sound.nx as f64;
    if window_duration>duration{return Err("El sonido es más corto que la ventana de análisis")}
    let number=((duration-window_duration)/time_step).floor() as usize;
    let frames=number.checked_add(1).ok_or("Demasiados cuadros")?;
    let mid=sound.x1-0.5*sound.dx+0.5*duration;
    let span=frames as f64*time_step;
    Ok((frames,mid-0.5*span+0.5*time_step))
}

// fon/Sound_to_Intensity.cpp. The upstream public wrapper fixes veryAccurate=false.
pub fn sound_to_intensity(sound:&Sound,pitch_floor:f64,mut time_step:f64,subtract_mean_pressure:bool)->Result<Intensity,&'static str>{
    if !pitch_floor.is_finite()||pitch_floor<=0.0{return Err("El suelo debe ser positivo")}
    if !time_step.is_finite()||time_step<0.0{return Err("Paso temporal inválido")}
    if sound.dx<=0.0{return Err("Paso del sonido inválido")}
    let period_ceiling=1.0/pitch_floor;
    let logical_window_duration=3.2*period_ceiling;
    if time_step==0.0 {time_step=logical_window_duration/4.0}
    let physical_window_duration=2.0*logical_window_duration;
    let half_duration=0.5*physical_window_duration;
    let (frames,first)=short_term_analysis(sound,physical_window_duration,time_step)?;
    let half=(half_duration/sound.dx).floor() as usize;
    let window:Vec<_>=(0..=2*half).map(|i|{
        let x=(i as f64-half as f64)*sound.dx/half_duration;
        let root=(1.0-x*x).max(0.0).sqrt();
        num_bessel_i0_f((2.0*PI*PI+0.5)*root)
    }).collect();
    let mut values=Vec::new();
    values.try_reserve_exact(frames).map_err(|_|"No hay memoria para la serie")?;
    for iframe in 0..frames{
        let mid_time=(iframe as f64).mul_add(time_step,first);
        // Sampled_xToNearestIndex and Melder_iround_tieUp use 1-based indexing.
        let centre=(((mid_time-sound.x1)/sound.dx+1.0)+0.5).floor() as isize;
        let left=(centre-half as isize).max(1);
        let right=(centre+half as isize).min(sound.nx as isize);
        if right<left{return Err("Intervalo de muestras inválido")}
        let start=(half as isize+left-centre) as usize;
        let mut sumxw=0.0;
        let mut sumw=0.0;
        for channel in sound.z{
            let amplitude=&channel[(left-1) as usize..right as usize];
            let mean=if subtract_mean_pressure{amplitude.iter().sum::<f64>()/amplitude.len() as f64}else{0.0};
            for (i,&sample) in amplitude.iter().enumerate(){
                let a=sample-mean;
                sumxw+=a*a*window[start+i];
                sumw+=window[start+i];
            }
        }
        let intensity=sumxw/sumw;
        let threshold=2.0e-5;
        let ratio=intensity/(threshold*threshold);
        values.push(if ratio<1.0e-30{-300.0}else{10.0*ratio.log10()});
    }
    Ok(Intensity{xmin:sound.xmin,xmax:sound.xmax,x1:first,dx:time_step,values})
}
pub fn intensity_downto_intensity_tier(i:&Intensity)->IntensityTier{
    IntensityTier{xmin:i.xmin,xmax:i.xmax,points:i.values.iter().enumerate().map(|(k,&v)|((k as f64).mul_add(i.dx,i.x1),v)).collect()}
}
pub fn sound_to_intensity_tier(sound:&Sound,floor:f64,step:f64,subtract_mean:bool)->Result<IntensityTier,&'static str>{
    Ok(intensity_downto_intensity_tier(&sound_to_intensity(sound,floor,step,subtract_mean)?))
}

#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn silence_and_tier(){
    let samples=[0.;8000];let z=[&samples[..]];let s=Sound::new(&z,8000.).unwrap();
    let t=sound_to_intensity_tier(&s,100.,0.,true).unwrap();
    assert!(t.points.iter().all(|p|p.1== -300.));
    assert_eq!(t.points.len(),117);
    assert!((t.points[0].0-0.036).abs()<1e-12);
 }
 #[test]fn stereo_opposite_polarity(){
    let a=[1.;1024];let b=[-1.;1024];let z=[&a[..],&b[..]];let s=Sound::new(&z,16000.).unwrap();
    let v=sound_to_intensity(&s,100.,0.,false).unwrap();
    assert_eq!(v.values.len(),1);
    assert!((v.values[0]-93.97940008672037).abs()<1e-10);
    assert_eq!(sound_to_intensity(&s,100.,0.,true).unwrap().values[0],-300.);
 }
 #[test]fn errors(){
    let x=[0.;80];let z=[&x[..]];let s=Sound::new(&z,8000.).unwrap();
    for (f,t) in [(75.,0.),(0.,0.),(f64::NAN,0.),(100.,-1.)]{assert!(sound_to_intensity(&s,f,t,true).is_err())}
 }
}
