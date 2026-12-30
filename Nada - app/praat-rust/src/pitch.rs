// SPDX-License-Identifier: GPL-3.0-or-later
// Direct Rust translation, 2026-12-26, from Praat 7.0.04, praat/praat 8909a1f7e79738ce815e0171ad3685bdfc9f5ef7.
// fon/Sound_to_Pitch.cpp (c) 1992-2005,2007-2012,2014-2020,2023-2026 Paul Boersma: todo el archivo.
// fon/Pitch.cpp, Pitch_pathFinder y v_getValueAtSample; fon/Sound_to_Harmonicity.cpp. Paul Boersma. See COPYING.
//
// Los acumuladores longdouble (80 bits) se sustituyen por f64, con suma compensada donde la suma resta.
use super::{Sound,PI,num::*};
use rustfft::{Fft,FftPlanner};
use std::sync::Arc;

#[derive(Clone,Copy,PartialEq,Debug)]
pub enum Method{AcHanning,AcGauss,FccNormal,FccAccurate}

#[derive(Clone,Copy,Default,Debug)]
pub struct Candidate{pub frequency:f64,pub strength:f64}

/// El primer candidato es el elegido por el camino.
#[derive(Clone,Default,Debug)]
pub struct Frame{pub intensity:f64,pub candidates:Vec<Candidate>}

#[derive(Clone,Debug)]
pub struct Pitch{pub grid:Grid,pub ceiling:f64,pub frames:Vec<Frame>}

#[derive(Clone,Copy,Debug)]
pub struct Settings{
    pub time_step:f64,pub floor:f64,pub ceiling:f64,pub max_candidates:usize,pub very_accurate:bool,
    pub silence_threshold:f64,pub voicing_threshold:f64,
    pub octave_cost:f64,pub octave_jump_cost:f64,pub voiced_unvoiced_cost:f64
}
impl Settings{
    /// Valores iniciales de los métodos "raw": 75-600 Hz.
    pub fn raw()->Self{Self{time_step:0.0,floor:75.0,ceiling:600.0,max_candidates:15,very_accurate:false,
        silence_threshold:0.03,voicing_threshold:0.45,octave_cost:0.01,octave_jump_cost:0.35,voiced_unvoiced_cost:0.14}}
    /// Valores iniciales de los métodos filtrados: 50-800 Hz, con `ceiling` como "pitch top".
    pub fn filtered()->Self{Self{floor:50.0,ceiling:800.0,silence_threshold:0.09,voicing_threshold:0.50,octave_cost:0.055,..Self::raw()}}
}

fn is_voiced(f:f64,ceiling:f64)->bool{f>0.0&&f<ceiling}

struct Setup<'a>{
    me:&'a Sound<'a>,s:Settings,method:Method,dt_window:f64,nsamp_window:usize,halfnsamp_window:usize,
    maximum_lag:usize,nsamp_fft:usize,nsamp_period:usize,halfnsamp_period:usize,
    brent_ixmax:usize,peak:Peak,global_peak:f64,window:Vec<f64>,window_r:Vec<f64>,
    fft:Option<(Arc<dyn Fft<f64>>,Arc<dyn Fft<f64>>)>
}
struct Buffers{frame:Vec<Vec<f64>>,data:Vec<C>,ac:Vec<C>,r:Vec<f64>,scratch:Vec<C>}

/// Suma compensada de dos f64.
#[derive(Clone,Copy,Default)]
struct Wide{hi:f64,lo:f64}
impl Wide{
    fn add(&mut self,x:f64){let s=self.hi+x;let b=s-self.hi;self.lo+=(self.hi-(s-b))+(x-b);self.hi=s}
    fn get(&self)->f64{self.hi+self.lo}
}

/// Producto escalar de (x-m) por (y-m).
fn centred_dot(x:&[f64],y:&[f64],m:f64)->f64{
    let mut lanes=[0.0f64;8];
    let (a,b)=(x.chunks_exact(8),y.chunks_exact(8));
    let tail:f64=a.remainder().iter().zip(b.remainder()).map(|(p,q)|(p-m)*(q-m)).sum();
    for (p,q) in a.zip(b) {for k in 0..8 {lanes[k]+=(p[k]-m)*(q[k]-m)}}
    lanes.iter().sum::<f64>()+tail
}

fn sound_into_pitch_frame(q:&Setup,b:&mut Buffers,t:f64)->Frame{
    let me=q.me;
    let grid=me.grid();
    let nx=me.nx as isize;
    let left_sample=grid.low(t);
    let right_sample=left_sample+1;
    let correlation=matches!(q.method,Method::FccNormal|Method::FccAccurate);
    let mut local_mean=vec![0.0;me.z.len()];
    for (channel,z) in me.z.iter().enumerate() {
        // Media local: un periodo máximo a cada lado.
        let start=right_sample-q.nsamp_period as isize;
        let end=left_sample+q.nsamp_period as isize;
        let clip=&z[(start.max(1)-1) as usize..end.min(nx) as usize];
        local_mean[channel]=clip.iter().sum::<f64>()/(2*q.nsamp_period) as f64;
        let start=(right_sample-q.halfnsamp_window as isize-1).max(0) as usize;
        for j in 0..q.nsamp_window {
            let v=z[(start+j).min(me.nx-1)]-local_mean[channel];
            b.frame[channel][j]=if correlation {v} else {v*q.window[j]};
        }
    }
    // Pico local: medio periodo máximo a cada lado.
    let start=(q.halfnsamp_window+1).saturating_sub(q.halfnsamp_period).max(1);
    let end=(q.halfnsamp_window+q.halfnsamp_period).min(q.nsamp_window);
    let local_peak=b.frame.iter().flat_map(|f|&f[start-1..end]).fold(0.0f64,|m,v|m.max(v.abs()));
    let intensity=if local_peak>q.global_peak {1.0} else {local_peak/q.global_peak};

    // r[c+i] = correlación con retardo i.
    let c=q.nsamp_window;
    let r=&mut b.r;
    r[c]=1.0;
    if correlation {
        let start_time=t-0.5*(1.0/q.s.floor+q.dt_window);
        let start=grid.low(start_time).max(1);
        let span=((q.maximum_lag+q.nsamp_window) as isize).min(nx+1-start) as usize;
        let local_maximum_lag=span.saturating_sub(q.nsamp_window);
        let offset=start as usize-1;
        let n=q.nsamp_window;
        let mut sumx2=0.0;
        for (z,&m) in me.z.iter().zip(&local_mean) {let a=&z[offset..offset+n];sumx2+=centred_dot(a,a,m)}
        let mut sumy2=Wide{hi:sumx2,lo:0.0};
        r[..].fill(0.0);
        r[c]=1.0;
        for i in 1..=local_maximum_lag {
            let mut product=0.0;
            for (z,&m) in me.z.iter().zip(&local_mean) {
                let amp=&z[offset..];
                let (y0,yz)=(amp[i-1]-m,amp[i+n-1]-m);
                sumy2.add(yz*yz);sumy2.add(-y0*y0);
                product+=centred_dot(&amp[..n],&amp[i..i+n],m);
            }
            let x2y2=sumx2*sumy2.get();
            let v=if x2y2<=0.0 {0.0} else {product/x2y2.sqrt()};
            r[c+i]=v;r[c-i]=v;
        }
    } else {
        let (forward,backward)=q.fft.as_ref().unwrap();
        b.ac.fill(C::default());
        for f in &b.frame {
            for (d,&v) in b.data.iter_mut().zip(f) {*d=C::new(v,0.0)}
            b.data[f.len()..].fill(C::default());
            forward.process_with_scratch(&mut b.data,&mut b.scratch);
            for (a,d) in b.ac.iter_mut().zip(&b.data) {a.re+=d.norm_sqr()}
        }
        backward.process_with_scratch(&mut b.ac,&mut b.scratch);
        for i in 1..=q.brent_ixmax {
            let v=b.ac[i].re/(b.ac[0].re*q.window_r[i]);
            r[c+i]=v;r[c-i]=v;
        }
    }

    // El primer candidato, siempre presente, es la ausencia de voz.
    let mut candidates=vec![Candidate::default()];
    if local_peak==0.0 {return Frame{intensity,candidates}}
    let mut imax=vec![0usize];
    let dx=me.dx;
    let brent=q.brent_ixmax;
    let y=&r[c-brent..=c+brent]; // índice de Praat = retardo + brent + 1
    let base=(brent+1) as f64;
    let log2=|v:f64|v.log2();
    for i in 2..q.maximum_lag.min(brent) {
        let (r0,rl,rr)=(r[c+i],r[c+i-1],r[c+i+1]);
        if !(r0>0.5*q.s.voicing_threshold&&r0>rl&&r0>=rr) {continue}
        let dr=0.5*(rr-rl);
        let d2r=(r0-rl)+(r0-rr);
        let frequency=1.0/dx/(i as f64+dr/d2r);
        let mut strength=interpolate_sinc(y,1.0/dx/frequency+base,30);
        if strength>1.0 {strength=1.0/strength}
        if candidates.len()<q.s.max_candidates {
            candidates.push(Candidate{frequency,strength});
            imax.push(i);
        } else {
            let mut weakest=2.0;
            let mut place=0;
            for (k,v) in candidates.iter().enumerate().skip(1) {
                let local=v.strength-q.s.octave_cost*log2(q.s.floor/v.frequency);
                if local<weakest {weakest=local;place=k}
            }
            if place>0&&strength-q.s.octave_cost*log2(q.s.floor/frequency)>weakest {
                candidates[place]=Candidate{frequency,strength};
                imax[place]=i;
            }
        }
    }
    // Segunda pasada: máximo de la interpolación sin(x)/x.
    for (v,&i) in candidates.iter_mut().zip(&imax).skip(1) {
        if q.method!=Method::AcHanning||v.frequency>0.0/dx {
            let peak=if v.frequency>0.3/dx {Peak::Sinc700} else {q.peak};
            let (x,height)=improve_maximum(y,i+brent+1,peak);
            v.frequency=1.0/dx/(x-base);
            v.strength=if height>1.0 {1.0/height} else {height};
        }
    }
    Frame{intensity,candidates}
}

/// Sound_to_Pitch_any.
pub fn sound_to_pitch_any(me:&Sound,method:Method,mut periods_per_window:f64,mut s:Settings)->Result<Pitch,String>{
    let bad=|v:f64|!v.is_finite();
    if bad(s.floor)||s.floor<=0.0||bad(s.ceiling)||s.ceiling<=s.floor {return Err("Las alturas mínima y máxima deben ser positivas y crecientes.".into())}
    if s.max_candidates<2 {return Err("Hacen falta al menos dos candidatos.".into())}
    if bad(s.time_step)||bad(periods_per_window)||periods_per_window<=0.0 {return Err("Parámetros de altura inválidos.".into())}
    let dx=me.dx;
    if (s.max_candidates as f64)<s.ceiling/s.floor {s.max_candidates=(s.ceiling/s.floor).floor() as usize}
    if s.time_step<=0.0 {s.time_step=periods_per_window/s.floor/4.0}
    let (peak,depth)=match method{
        Method::AcHanning=>(Peak::Sinc70,0.5),
        Method::AcGauss=>{periods_per_window*=2.0;(Peak::Sinc700,0.25)}
        Method::FccNormal=>(Peak::Sinc70,1.0),
        Method::FccAccurate=>(Peak::Sinc700,1.0)
    };
    let correlation=matches!(method,Method::FccNormal|Method::FccAccurate);
    let duration=dx*me.nx as f64;
    if s.floor<periods_per_window/duration {
        return Err(format!("Para este sonido la altura mínima no puede ser menor que {:.3} Hz.",periods_per_window/duration))
    }
    let nsamp_period=(1.0/dx/s.floor).floor() as usize;
    let halfnsamp_period=nsamp_period/2+1;
    s.ceiling=s.ceiling.min(0.5/dx);
    let dt_window=periods_per_window/s.floor;
    let halfnsamp_window=((dt_window/dx).floor() as usize/2).saturating_sub(1);
    if halfnsamp_window<2 {return Err("La ventana de análisis es demasiado corta.".into())}
    let nsamp_window=halfnsamp_window*2;
    let maximum_lag=((nsamp_window as f64/periods_per_window).floor() as usize+2).min(nsamp_window);
    let window_duration=if correlation {1.0/s.floor+dt_window} else {dt_window};
    let (n,t1)=frames(me,window_duration,s.time_step,"El análisis de altura no daría ningún cuadro.")?;
    if n>5_000_000 {return Err("Demasiados cuadros. Aumenta el paso.".into())}
    let grid=Grid{xmin:me.xmin,xmax:me.xmax,nx:n,dx:s.time_step,x1:t1};
    let mut global_peak=0.0f64;
    for z in me.z {
        let mut sum=Wide::default();
        for &v in *z {sum.add(v)}
        let mean=sum.get()/z.len() as f64;
        global_peak=z.iter().fold(global_peak,|m,v|m.max((v-mean).abs()));
    }
    if global_peak==0.0 {
        return Ok(Pitch{grid,ceiling:s.ceiling,frames:vec![Frame{intensity:0.0,candidates:vec![Candidate::default()]};n]})
    }
    let brent_ixmax=(nsamp_window as f64*depth).floor() as usize;
    let (mut nsamp_fft,mut window,mut window_r,mut fft)=(0,Vec::new(),Vec::new(),None);
    if !correlation {
        nsamp_fft=1;
        while (nsamp_fft as f64)<nsamp_window as f64*(1.0+depth) {nsamp_fft*=2}
        let mut planner=FftPlanner::new();
        let (forward,backward)=(planner.plan_fft_forward(nsamp_fft),planner.plan_fft_inverse(nsamp_fft));
        let m=(nsamp_window+1) as f64;
        window=(1..=nsamp_window).map(|i|if method==Method::AcGauss {
            let (imid,edge)=(0.5*m,(-12.0f64).exp());
            let d=i as f64-imid;
            ((-48.0*d*d/m/m).exp()-edge)/(1.0-edge)
        } else {0.5-0.5*(2.0*PI*i as f64/m).cos()}).collect();
        let mut data:Vec<C>=window.iter().map(|&v|C::new(v,0.0)).collect();
        data.resize(nsamp_fft,C::default());
        forward.process(&mut data);
        for v in &mut data {*v=C::new(v.norm_sqr(),0.0)}
        backward.process(&mut data);
        let zero=data[0].re;
        window_r=data.iter().map(|v|v.re/zero).collect();
        window_r[0]=1.0;
        fft=Some((forward,backward));
    }
    let q=Setup{me,s,method,dt_window,nsamp_window,halfnsamp_window,maximum_lag,nsamp_fft,nsamp_period,
        halfnsamp_period,brent_ixmax,peak,global_peak,window,window_r,fft};
    let list=parallel(n,||Buffers{
        frame:vec![vec![0.0;q.nsamp_window];me.z.len()],data:vec![C::default();q.nsamp_fft],ac:vec![C::default();q.nsamp_fft],
        r:vec![0.0;2*q.nsamp_window+1],
        scratch:vec![C::default();q.fft.as_ref().map_or(0,|f|f.0.get_inplace_scratch_len().max(f.1.get_inplace_scratch_len()))]
    },|b,i|sound_into_pitch_frame(&q,b,grid.x(i as isize+1)));
    let mut pitch=Pitch{grid,ceiling:s.ceiling,frames:list};
    pitch.path_finder(&s);
    Ok(pitch)
}

impl Pitch{
    /// Pitch_pathFinder, sin las opciones de depuración ni "pull formants".
    pub fn path_finder(&mut self,s:&Settings){
        let ceiling=s.ceiling;
        self.ceiling=ceiling;
        let correction=0.01/self.grid.dx;
        let jump=s.octave_jump_cost*correction;
        let voicing=s.voiced_unvoiced_cost*correction;
        let mut delta:Vec<Vec<f64>>=self.frames.iter().map(|frame|{
            let quiet=if s.silence_threshold<=0.0 {0.0}
                else {2.0-frame.intensity/(s.silence_threshold/(1.0+s.voicing_threshold))};
            let unvoiced=s.voicing_threshold+quiet.max(0.0);
            frame.candidates.iter().map(|c|if is_voiced(c.frequency,ceiling)
                {c.strength-s.octave_cost*(ceiling/c.frequency).log2()} else {unvoiced}).collect()
        }).collect();
        let mut psi:Vec<Vec<usize>>=delta.iter().map(|d|vec![0;d.len()]).collect();
        for i in 1..self.frames.len() {
            let (before,rest)=delta.split_at_mut(i);
            let (previous,current)=(&before[i-1],&mut rest[0]);
            let first:Vec<(bool,f64)>=self.frames[i-1].candidates.iter().map(|c|(is_voiced(c.frequency,ceiling),c.frequency)).collect();
            for (k2,c2) in self.frames[i].candidates.iter().enumerate() {
                let voiced2=is_voiced(c2.frequency,ceiling);
                let (mut maximum,mut place)=(-1e30,0);
                for (k1,&(voiced1,f1)) in first.iter().enumerate() {
                    let cost=match (voiced1,voiced2) {
                        (false,false)=>0.0,
                        (true,true)=>if jump==0.0 {0.0} else {jump*(f1/c2.frequency).log2().abs()},
                        _=>voicing
                    };
                    let value=previous[k1]-cost+current[k2];
                    if value>maximum {maximum=value;place=k1}
                }
                current[k2]=maximum;
                psi[i][k2]=place;
            }
        }
        let Some(last)=delta.last() else {return};
        let mut place=0;
        for (k,&v) in last.iter().enumerate() {if v>last[place] {place=k}}
        for i in (0..self.frames.len()).rev() {
            self.frames[i].candidates.swap(0,place);
            place=psi[i][place];
        }
    }
    /// Altura elegida en el cuadro i, desde 1. NaN si no hay voz.
    pub fn value(&self,i:isize)->f64{
        if i<1||i>self.frames.len() as isize {return f64::NAN}
        let f=self.frames[i as usize-1].candidates[0].frequency;
        if is_voiced(f,self.ceiling) {f} else {f64::NAN}
    }
    /// Pitch_getValueAtTime (HERTZ, interpolación lineal).
    pub fn value_at_time(&self,t:f64)->f64{self.grid.value_at(t,|i|self.value(i))}
    /// Pitch_getVoicedIntervalAfter.
    pub(crate) fn voiced_interval_after(&self,after:f64)->Option<(f64,f64)>{
        let g=&self.grid;
        let n=self.frames.len() as isize;
        let mut left=g.high(after);
        if left>n {return None}
        left=left.max(1);
        while left<=n&&self.value(left).is_nan() {left+=1}
        if left>n {return None}
        let mut right=left;
        while right<=n&&!self.value(right).is_nan() {right+=1}
        right-=1;
        let a=g.x(left)-0.5*g.dx;
        let b=g.x(right)+0.5*g.dx;
        if a>=g.xmax-0.5*g.dx {return None}
        let (a,b)=(a.max(g.xmin),b.min(g.xmax));
        (b>after).then_some((a,b))
    }
}

/// Sound_to_Pitch_rawAc.
pub fn raw_ac(me:&Sound,s:Settings)->Result<Pitch,String>{
    sound_to_pitch_any(me,if s.very_accurate {Method::AcGauss} else {Method::AcHanning},3.0,s)
}
/// Sound_to_Pitch_rawCc.
pub fn raw_cc(me:&Sound,s:Settings)->Result<Pitch,String>{
    sound_to_pitch_any(me,if s.very_accurate {Method::FccAccurate} else {Method::FccNormal},1.0,s)
}
fn low_pass(me:&Sound,top:f64,attenuation:f64)->Result<OwnedSound,String>{
    if !(attenuation>0.0&&attenuation<1.0) {return Err("La atenuación debe estar entre 0 y 1.".into())}
    let cutoff=top/(-2.0*attenuation.ln()).sqrt();
    let mut out=OwnedSound::copy(me);
    for (k,z) in me.z.iter().enumerate() {
        let one=[*z];
        let mut spectrum=sound_to_spectrum(&Sound{z:&one,..*me},true);
        for (i,v) in spectrum.z.iter_mut().enumerate() {
            let f=i as f64*spectrum.dx/cutoff;
            *v*=(-0.5*f*f).exp();
        }
        out.z[k]=spectrum_to_samples(&spectrum);
        out.z[k].truncate(me.nx);
    }
    Ok(out)
}
/// Sound_to_Pitch_filteredAc. `s.ceiling` es el "pitch top".
pub fn filtered_ac(me:&Sound,s:Settings,attenuation_at_top:f64)->Result<Pitch,String>{
    low_pass(me,s.ceiling,attenuation_at_top)?.with(|x|raw_ac(x,s))
}
/// Sound_to_Pitch_filteredCc.
pub fn filtered_cc(me:&Sound,s:Settings,attenuation_at_top:f64)->Result<Pitch,String>{
    low_pass(me,s.ceiling,attenuation_at_top)?.with(|x|raw_cc(x,s))
}

pub struct Harmonicity{pub grid:Grid,pub values:Vec<f64>}

fn harmonicity(me:&Sound,method:Method,dt:f64,floor:f64,silence:f64,periods:f64)->Result<Harmonicity,String>{
    let p=sound_to_pitch_any(me,method,periods,Settings{time_step:dt,floor,ceiling:0.5/me.dx,max_candidates:15,very_accurate:false,
        silence_threshold:silence,voicing_threshold:0.0,octave_cost:0.0,octave_jump_cost:0.0,voiced_unvoiced_cost:0.0})?;
    let values=p.frames.iter().map(|f|{
        let c=f.candidates[0];
        let r=c.strength;
        if c.frequency==0.0 {-200.0} else if r<=1e-15 {-150.0} else if r>1.0-1e-15 {150.0} else {10.0*(r/(1.0-r)).log10()}
    }).collect();
    Ok(Harmonicity{grid:p.grid,values})
}
/// Sound_to_Harmonicity_ac. Valores iniciales de Praat: 0.01, 75, 0.1, 4.5.
pub fn harmonicity_ac(me:&Sound,dt:f64,floor:f64,silence:f64,periods:f64)->Result<Harmonicity,String>{harmonicity(me,Method::AcGauss,dt,floor,silence,periods)}
/// Sound_to_Harmonicity_cc. Valores iniciales de Praat: 0.01, 75, 0.1, 1.0.
pub fn harmonicity_cc(me:&Sound,dt:f64,floor:f64,silence:f64,periods:f64)->Result<Harmonicity,String>{harmonicity(me,Method::FccAccurate,dt,floor,silence,periods)}

#[cfg(test)]
mod tests{
    use super::*;
    fn tone(f:f64,n:usize)->Vec<f64>{(0..n).map(|i|(2.0*PI*f*(i as f64+0.5)/16000.0).sin()*0.5).collect()}
    #[test]fn finds_a_tone_with_every_method(){
        let x=tone(220.0,8000);
        let z=[&x[..]];
        let s=Sound::new(&z,16000.0).unwrap();
        for p in [raw_ac(&s,Settings::raw()),raw_cc(&s,Settings::raw()),filtered_ac(&s,Settings::filtered(),0.03),filtered_cc(&s,Settings::filtered(),0.03)] {
            let p=p.unwrap();
            for i in 3..=p.frames.len() as isize-3 {assert!((p.value(i)-220.0).abs()<0.05,"{}",p.value(i))}
        }
        assert!(harmonicity_cc(&s,0.01,75.0,0.1,1.0).unwrap().values.iter().all(|v|*v>40.0));
    }
    #[test]fn silence_is_voiceless(){
        let x=vec![0.0;8000];
        let z=[&x[..]];
        let p=raw_ac(&Sound::new(&z,16000.0).unwrap(),Settings::raw()).unwrap();
        assert!((1..=p.frames.len() as isize).all(|i|p.value(i).is_nan()));
    }
    #[test]fn rejects_bad_input(){
        let x=tone(220.0,100);
        let z=[&x[..]];
        let s=Sound::new(&z,16000.0).unwrap();
        assert!(raw_ac(&s,Settings::raw()).is_err());
        assert!(raw_ac(&s,Settings{floor:0.0,..Settings::raw()}).is_err());
    }
}
