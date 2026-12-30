// SPDX-License-Identifier: GPL-3.0-or-later
// fon/Sound_and_Spectrogram.cpp, Sound_to_Spectrogram_e
// Copyright (C) 1992-2011,2014-2020,2023,2025 Paul Boersma
// Rust port 2026-12-25, crate rustfft for NUMfft_forward. See COPYING.
use super::{Sound, PI};
use rustfft::{num_complex::Complex, FftPlanner};

pub struct Spectrogram {
    pub x1:f64, pub dx:f64, pub y1:f64, pub dy:f64,
    pub nt:usize, pub nf:usize, pub power:Vec<f64>
}

pub fn sound_to_spectrogram_e(
    sound:&Sound, effective_width:f64, mut fmax:f64,
    min_time:f64, min_frequency:f64, window_type:&str,
    time_oversampling:f64, freq_oversampling:f64
)->Result<Spectrogram,&'static str>{
    if ![effective_width,min_time,min_frequency,time_oversampling,freq_oversampling]
        .iter().all(|v|v.is_finite()&&*v>0.0) || !fmax.is_finite() {
        return Err("Parámetros inválidos")
    }
    let nyquist=0.5/sound.dx;
    let physical_width=if window_type=="gaussian" {2.*effective_width} else {effective_width};
    let effective_time=effective_width/PI.sqrt();
    let effective_freq=1./effective_time;
    let dt=min_time.max(effective_time/time_oversampling);
    let mut df=min_frequency.max(effective_freq/freq_oversampling);
    let duration=sound.dx*sound.nx as f64;
    let approx=(physical_width/sound.dx).floor() as usize;
    if approx<4 || physical_width>duration {return Err("Duración o longitud de ventana insuficiente")}
    let half=approx/2-1;
    let len=half*2;
    let nt=1usize.checked_add(((duration-physical_width)/dt).floor() as usize).ok_or("Demasiados cuadros")?;
    let t1=sound.x1+0.5*((sound.nx-1) as f64).mul_add(sound.dx,-((nt-1) as f64*dt));
    if fmax<=0.0 || fmax>nyquist {fmax=nyquist}
    let mut nf=(fmax/df).floor() as usize;
    if nf<1 {return Err("No hay bandas de frecuencia")}
    let mut size=1usize;
    while size<len || (size as f64)<2.*nf as f64*(nyquist/fmax){
        if size>=1<<22 {return Err("FFT demasiado grande")}
        size*=2;
    }
    let bin=((df*sound.dx*size as f64).floor() as usize).max(1);
    let hz=1./(sound.dx*size as f64);
    df=bin as f64*hz;
    nf=(fmax/df).floor() as usize;
    if nf<1||nf>size/2/bin {return Err("Frecuencia fuera del intervalo")}
    if nt>8_000_000/nf {return Err("Selecciona un intervalo más breve")}
    let mut window=Vec::with_capacity(len);
    let mut ssq=0.;
    for i in 1..=len {
        let n=physical_width/sound.dx;
        let phase=i as f64/n;
        let w=match window_type{
            "square"=>1.,
            "hamming"=>0.54-0.46*(2.*PI*phase).cos(),
            "bartlett"=>1.-(2.*phase-1.).abs(),
            "welch"=>1.-(2.*phase-1.)*(2.*phase-1.),
            "hanning"=>0.5*(1.-(2.*PI*phase).cos()),
            "gaussian"=>{
                let edge=(-12.0f64).exp();
                let p=(i as f64-0.5*(len+1) as f64)/n;
                ((-48.*p*p).exp()-edge)/(1.-edge)
            }
            _=>return Err("Ventana desconocida"),
        };
        window.push(w);
        ssq+=w*w;
    }
    let scale=1./ssq/bin as f64;
    let fft=FftPlanner::<f64>::new().plan_fft_forward(size);
    let mut data=vec![Complex::default();size];
    let mut scratch=vec![Complex::default();fft.get_inplace_scratch_len()];
    let mut spectrum=vec![0.;size/2+1];
    let mut power=Vec::with_capacity(nt*nf);
    for frame in 0..nt {
        let t=(frame as f64).mul_add(dt,t1);
        let left=((t-sound.x1)/sound.dx+1.).floor() as usize;
        let start=left.checked_sub(half).ok_or("Inicio fuera de la señal")?;
        if start+len>sound.nx{return Err("Fin fuera de la señal")}
        spectrum.fill(0.);
        for channel in sound.z {
            for j in 0..len {data[j]=Complex::new(channel[start+j]*window[j],0.)}
            data[len..].fill(Complex::default());
            fft.process_with_scratch(&mut data,&mut scratch);
            for (s,v) in spectrum.iter_mut().zip(&data){*s+=v.re*v.re+v.im*v.im}
        }
        if sound.z.len()>1 {for s in &mut spectrum{*s/=sound.z.len() as f64}}
        for band in 0..nf{
            power.push(spectrum[band*bin..(band+1)*bin].iter().sum::<f64>()*scale);
        }
    }
    Ok(Spectrogram{x1:t1,dx:dt,y1:0.5*(df-hz),dy:df,nt,nf,power})
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn identical_channels(){
        let wave:Vec<_>=(0..4800).map(|i|(i as f64*0.1).sin()).collect();
        let calc=|channels:&[&[f64]]|sound_to_spectrogram_e(&Sound::new(channels,48000.).unwrap(),0.005,5000.,0.002,20.,"gaussian",8.,8.).unwrap();
        let a=calc(&[&wave]);let b=calc(&[&wave,&wave]);
        assert_eq!(a.power,b.power);
        assert_eq!(a.power.len(),a.nt*a.nf);
    }
}
