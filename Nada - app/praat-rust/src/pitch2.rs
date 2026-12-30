// SPDX-License-Identifier: GPL-3.0-or-later
// Direct Rust translation, 2026-12-26, from Praat 7.0.04, praat/praat 8909a1f7e79738ce815e0171ad3685bdfc9f5ef7.
// dwtools/Sound_to_Pitch2.cpp (c) 1993-2019 David Weenink: Sound_to_Pitch_shs y Sound_to_Pitch_SPINET.
// dwtools/Sound_to_SPINET.cpp, SPINET.cpp y SPINET_to_Pitch.cpp, David Weenink. dwtools/Pitch_extensions.cpp: candidatos.
// dwtools/Sound_extensions.cpp: Sound_correlateParts, Sound_localPeak, Sound_into_Sound, Sound_power, Sound_createGammaTone.
// dwsys/NUM2.cpp: interpolación por splines cúbicos. melder/NUMear.cpp: escala ERB. fon/Sound.cpp: Sounds_convolve. See COPYING.
use super::{Sound,PI,formant::resample,num::*,pitch::{Candidate,Frame,Pitch}};
use rustfft::FftPlanner;

const LOG2E:f64=1.4426950408889634;
fn log2(x:f64)->f64{x.ln()*LOG2E}
pub fn hertz_to_erb(f:f64)->f64{if f<0.0 {f64::NAN} else {11.17*((f+312.0)/(f+14680.0)).ln()+43.0}}
pub fn erb_to_hertz(e:f64)->f64{let d=((e-43.0)/11.17).exp();if e<0.0 {f64::NAN} else {(14680.0*d-312.0)/(1.0-d)}}

impl Frame{
    /// Pitch_Frame_addPitch: si no cabe, sustituye al candidato sonoro más débil.
    fn add(&mut self,frequency:f64,strength:f64,most:usize){
        let c=Candidate{frequency,strength};
        if self.candidates.len()<most {return self.candidates.push(c)}
        let (mut pos,mut weakest)=(None,1e308);
        for (i,v) in self.candidates.iter().enumerate() {if v.strength<weakest&&v.frequency>0.0 {weakest=v.strength;pos=Some(i)}}
        if let Some(i)=pos.filter(|_|!(strength<weakest)) {self.candidates[i]=c}
    }
    /// Pitch_Frame_getPitch: frecuencia y fuerza del mejor candidato sonoro.
    fn best(&self)->(f64,f64){
        let (mut pos,mut strength)=(0,-1.0);
        for (i,v) in self.candidates.iter().enumerate() {if v.strength>strength&&v.frequency>0.0 {strength=v.strength;pos=i}}
        (self.candidates[pos].frequency,strength)
    }
    /// Pitch_Frame_resizeStrengths.
    fn resize_strengths(&mut self,most:f64,unvoiced:f64){
        let c=&mut self.candidates;
        let (mut pos,mut strongest)=(0,c[0].strength);
        for (i,v) in c.iter().enumerate().skip(1) {if v.strength>strongest {strongest=v.strength;pos=i}}
        if strongest!=0.0 {for v in c.iter_mut() {v.strength*=most/strongest}}
        if most<unvoiced {if let Some(i)=c.iter().position(|v|v.frequency==0.0) {pos=i}}
        c.swap(0,pos);
    }
}

/// NUMcubicSplineInterpolation_getSecondDerivatives con derivadas segundas nulas en los extremos (yp1, ypn > 0.99e30).
fn spline(x:&[f64],y:&[f64])->Vec<f64>{
    let n=x.len();
    let (mut d,mut u)=(vec![0.0;n],vec![0.0;n]);
    for i in 1..n-1 {
        let sig=(x[i]-x[i-1])/(x[i+1]-x[i-1]);
        let p=sig*d[i-1]+2.0;
        d[i]=(sig-1.0)/p;
        u[i]=(y[i+1]-y[i])/(x[i+1]-x[i])-(y[i]-y[i-1])/(x[i]-x[i-1]);
        u[i]=(6.0*u[i]/(x[i+1]-x[i-1])-sig*u[i-1])/p;
    }
    d[n-1]=0.0;
    for k in (0..n-1).rev() {d[k]=d[k]*d[k+1]+u[k]}
    d
}
/// NUMcubicSplineInterpolation.
fn spline_at(x:&[f64],y:&[f64],d:&[f64],v:f64)->f64{
    let (mut lo,mut hi)=(1,x.len());
    while hi-lo>1 {let k=(hi+lo)/2;if x[k-1]>v {hi=k} else {lo=k}}
    let (lo,hi)=(lo-1,hi-1);
    let h=x[hi]-x[lo];
    let (a,b)=((x[hi]-v)/h,(v-x[lo])/h);
    a*y[lo]+b*y[hi]+((a*a*a-a)*d[lo]+(b*b*b-b)*d[hi])*(h*h)/6.0
}

fn local_mean(x:&[f64],g:&Grid,from:f64,to:f64)->f64{
    let (a,b)=(g.nearest(from).max(1),g.nearest(to).min(g.nx as isize));
    if a<=b {mean(&x[a as usize-1..b as usize])} else {f64::NAN}
}
/// NUMmean: suma en 80 bits en Praat, compensada aquí.
fn mean(x:&[f64])->f64{
    let (mut s,mut c)=(0.0f64,0.0);
    for &v in x {let t=s+v;c+=if s.abs()>=v.abs() {(s-t)+v} else {(v-t)+s};s=t}
    (s+c)/x.len() as f64
}
fn local_peak(x:&[f64],g:&Grid,from:f64,to:f64,reference:f64)->f64{
    let (a,b)=(g.nearest(from).max(1),g.nearest(to).min(g.nx as isize));
    let mut peak= -1e308;
    if from<=to&&a<=b {for v in &x[a as usize-1..b as usize] {let d=(v-reference).abs();if d>peak {peak=d}}}
    peak
}
fn correlate_parts(x:&[f64],g:&Grid,mut tx:f64,mut ty:f64,duration:f64)->f64{
    if ty<tx {std::mem::swap(&mut tx,&mut ty)}
    let (nbx,nby,ney)=(g.nearest(tx),g.nearest(ty),g.nearest(ty+duration));
    let increment=if nbx<1 {1-nbx} else {0};
    let decrement=if ney>g.nx as isize {ney-g.nx as isize} else {0};
    let ns=(duration/g.dx).floor() as isize-increment-decrement;
    if ns<1 {return 0.0}
    let part=|b:isize|{let b=(b+increment-1) as usize;&x[b..b+ns as usize]};
    let (a,b)=(part(nbx),part(nby));
    let xm=a.iter().sum::<f64>()/ns as f64;
    let ym=b.iter().sum::<f64>()/ns as f64;
    let (mut sxx,mut syy,mut sxy)=(0.0,0.0,0.0);
    for (p,q) in a.iter().zip(b) {let (p,q)=(p-xm,q-ym);sxx+=p*p;syy+=q*q;sxy+=p*q}
    let d:f64=sxx*syy;
    if d>0.0 {sxy/d.sqrt()} else {0.0}
}

fn enhance(a:&mut [f64]){
    let n=a.len();
    let mut top=Vec::new();   // posiciones desde 1
    if a[0]>a[1] {top.push(1)}
    for i in 2..n {if a[i-1]>a[i-2]&&a[i-1]>=a[i] {top.push(i)}}
    if a[n-1]>a[n-2] {top.push(n)}
    let mut zero=|from:isize,to:isize|if from<=to {a[from as usize-1..to as usize].fill(0.0)};
    if top.len()==1 {
        zero(1,top[0] as isize-3);zero(top[0] as isize+3,n as isize);
    } else {for w in top.windows(2) {zero(w[0] as isize+3,w[1] as isize-3)}}
}
fn smooth(a:&mut [f64]){
    let n=a.len();
    let mut before=0.0;
    for i in 0..n-1 {let v=a[i];a[i]=0.25*(before+2.0*v+a[i+1]);before=v}
    a[n-1]=0.25*(before+2.0*a[n-1]);
}
// Máximos de la suma, afinados con una parábola.
fn peaks(sum:&[f64],fmin:f64,df:f64,mut f:impl FnMut(f64,f64)){
    for k in 1..sum.len().saturating_sub(1) {
        let (y1,y2,y3)=(sum[k-1],sum[k],sum[k+1]);
        if y2>y1&&y2>=y3 {
            let (d,t)=(y1-2.0*y2+y3,y3-4.0*y2);
            let x=df*(y1-y3)/(2.0*d);
            f(2.0f64.powf(fmin+k as f64*df+x),(2.0*y1*(4.0*y2+y3)-y1*y1-t*t)/(8.0*d));
        }
    }
}

#[derive(Clone,Copy,Debug)]
pub struct ShsSettings{pub time_step:f64,pub floor:f64,pub max_candidates:usize,pub maximum_frequency:f64,pub subharmonics:usize,
    pub compression:f64,pub ceiling:f64,pub points_per_octave:usize}
impl Default for ShsSettings{
    fn default()->Self{Self{time_step:0.01,floor:50.0,max_candidates:15,maximum_frequency:1250.0,subharmonics:15,compression:0.84,ceiling:600.0,points_per_octave:48}}
}

/// Sound_to_Pitch_shs: suma de subarmónicos. Usa solo el primer canal, como Praat.
pub fn sound_to_pitch_shs(me:&Sound,s:&ShsSettings)->Result<Pitch,String>{
    if ![s.time_step,s.floor,s.maximum_frequency,s.compression,s.ceiling].iter().all(|v|v.is_finite()&&*v>0.0)
        ||s.max_candidates<1||s.subharmonics<1||s.points_per_octave<1 {return Err("Parámetros de SHS inválidos.".into())}
    if s.floor>=s.ceiling {return Err("La altura mínima debe ser menor que la máxima.".into())}
    if s.ceiling>=s.maximum_frequency {return Err("La frecuencia máxima debe superar a la altura máxima.".into())}
    let fs=2.0*s.maximum_frequency;
    let window=2.0/s.floor;
    let half=0.5*window;
    let ppo=s.points_per_octave as f64;
    let atans=ppo*log2(65.0/50.0)-1.0;
    let samples=(window*fs+0.5).floor() as usize;
    let nfft=samples.next_power_of_two().max(256);
    let nfft2=nfft/2+1;
    let df=fs/nfft as f64;
    let (fmin,fmax)=(log2(s.floor),log2(s.maximum_frequency));
    let points=((fmax-fmin)*ppo).floor() as usize;
    let dfl=(fmax-fmin)/(points as f64-1.0);
    let sound=resample(me,fs,50)?;
    sound.with(|sound|{
        let (nf,t1)=frames(sound,window,s.time_step,"El sonido es más corto que la ventana.")?;
        let (g,x)=(sound.grid(),sound.z[0]);
        let grid=Grid{xmin:me.xmin,xmax:me.xmax,nx:nf,dx:s.time_step,x1:t1};
        let hamming:Vec<f64>=(1..=samples).map(|i|0.54-0.46*(2.0*PI*((i as f64-0.5)/samples as f64)).cos()).collect();
        let global=local_peak(x,&g,g.xmin,g.xmax,local_mean(x,&g,g.xmin,g.xmax));
        // log2(0) no existe: el primer punto se coloca a la misma distancia que los dos siguientes.
        let mut fl:Vec<f64>=(0..nfft2).map(|i|log2(i as f64*df)).collect();
        fl[0]=2.0*fl[1]-fl[2];
        let weight:Vec<f64>=(1..=points).map(|i|0.5+(3.0*(i as f64-atans)/ppo).atan()/PI).collect();
        let fft=FftPlanner::new().plan_fft_forward(nfft);
        let list=parallel(nf,||vec![C::default();nfft],|d,k|{
            let mid=grid.x(k as isize+1);
            let start=g.nearest(mid-half);
            d.fill(C::default());
            for i in 0..samples {let j=start+i as isize;if j>=1&&j<=g.nx as isize {d[i].re=x[j as usize-1]*hamming[i]}}
            let peak=local_peak(x,&g,mid-half,mid+half,local_mean(x,&g,mid-3.0*half,mid+3.0*half));
            let mut frame=Frame{intensity:if peak>global {1.0} else {peak/global},candidates:Vec::new()};
            fft.process(d);
            let mut amplitude:Vec<f64>=d[..nfft2].iter().map(|v|(v.re*sound.dx).hypot(v.im*sound.dx)).collect();
            enhance(&mut amplitude);
            smooth(&mut amplitude);
            let second=spline(&fl,&amplitude);
            let al:Vec<f64>=(0..points).map(|j|{let v=spline_at(&fl,&amplitude,&second,fmin+j as f64*dfl);if v>0.0 {v*weight[j]} else {0.0}}).collect();
            let mut sum=vec![0.0;points];
            let mut hm=1.0;
            for m in 1..=s.subharmonics+1 {
                let shift=(ppo*log2(m as f64)).floor() as usize;
                for j in shift..points {sum[j-shift]+=al[j]*hm}
                hm*=s.compression;
            }
            frame.add(0.0,0.0,s.max_candidates);
            peaks(&sum,fmin,dfl,|f,v|frame.add(f,v,s.max_candidates));
            let (f0,_)=frame.best();
            let cc=if f0>0.0 {correlate_parts(x,&g,mid-1.0/f0,mid,1.0/f0)} else {0.0};
            frame.resize_strengths(cc,0.52);
            frame
        });
        Ok(Pitch{grid,ceiling:s.ceiling,frames:list})
    })
}

/// SPINET: salida del banco gammatone (y) y de la interacción cooperativa (s), con s[filtro][cuadro].
pub struct Spinet{pub grid:Grid,pub y1:f64,pub dy:f64,pub y:Vec<Vec<f64>>,pub s:Vec<Vec<f64>>}

/// Sound_to_SPINET, con las proporciones que reciba.
pub fn sound_to_spinet(me:&Sound,mut dt:f64,window:f64,fmin:f64,mut fmax:f64,filters:usize,excitation:f64,inhibition:f64)->Result<Spinet,String>{
    if ![dt,window,fmin,fmax,excitation,inhibition].iter().all(|v|v.is_finite()&&*v>0.0)||filters<1||fmin>=fmax {return Err("Parámetros de SPINET inválidos.".into())}
    let fs=1.0/me.dx;
    dt=dt.max(me.dx);
    fmax=fmax.min(fs/2.0);
    let (nt,t1)=frames(me,window,dt,"El sonido es más corto que la ventana.")?;
    let grid=Grid{xmin:me.xmin,xmax:me.xmax,nx:nt,dx:dt,x1:t1};
    let (y1,top)=(hertz_to_erb(fmin),hertz_to_erb(fmax));
    let dy=(top-y1)/filters as f64;
    const GAMMA:f64=4.0;
    const B:f64=1.02;
    let f:Vec<f64>=(0..filters).map(|i|erb_to_hertz(y1+i as f64*dy)).collect();
    let bw:Vec<f64>=f.iter().map(|f|2.0*PI*B*(f*(6.23e-6*f+93.39e-3)+28.52)).collect();
    let size=(window*fs).round() as usize;
    let edge=(-12.0f64).exp();
    let gauss:Vec<f64>=(1..=size).map(|i|{let p=(i as f64-0.5*(size+1) as f64)/size as f64;((-48.0*p*p).exp()-edge)*(1.0/(1.0-edge))}).collect();
    let tone_n=(0.1*fs+0.5).floor() as usize;
    let tdx=1.0/fs;
    let n3=me.nx+tone_n-1;
    let nfft=n3.next_power_of_two();
    let mut planner=FftPlanner::new();
    let (forward,backward)=(planner.plan_fft_forward(nfft),planner.plan_fft_inverse(nfft));
    let mut spectrum=vec![C::default();nfft];
    for (d,v) in spectrum.iter_mut().zip(me.z[0]) {d.re=*v}
    forward.process(&mut spectrum);
    let out=Grid{xmin:me.xmin,xmax:me.xmax+0.1,nx:n3,dx:me.dx,x1:me.x1+0.5/fs};
    let y=parallel(filters,||vec![C::default();nfft],|d,i|{
        let bb=(f[i]/1000.0)*(-f[i]/1000.0).exp();
        let correction=(GAMMA-1.0)/bw[i]-window/2.0;
        let most=((GAMMA-1.0)/(std::f64::consts::E*bw[i])).powf(GAMMA-1.0);
        d.fill(C::default());
        for (k,v) in d[..tone_n].iter_mut().enumerate() {
            // Praat pasa b como frecuencia y f[i] como ancho de banda (argumentos cambiados). Se conserva: véase MEJORAS.md.
            let t=(k as f64+0.5)*tdx;
            let (frequency,bandwidth)=(B,f[i]);
            if frequency>0.0&&frequency<fs/2.0 {v.re=t.powf(GAMMA-1.0)*(-2.0*PI*bandwidth*t).exp()*(2.0*PI*frequency*t).cos()}
        }
        forward.process(d);
        for (a,b) in d.iter_mut().zip(&spectrum) {*a*=b}
        backward.process(d);
        (1..=nt as isize).map(|j|{
            let start=out.nearest(grid.x(j)+correction);
            let mut sum=0.0;
            for (k,w) in gauss.iter().enumerate() {
                let p=start+k as isize;
                if p>=1&&p<=n3 as isize {let v=d[p as usize-1].re/nfft as f64*w;sum+=v*v}
            }
            sum.sqrt()*me.dx/window*bb/most
        }).collect::<Vec<f64>>()
    });
    let area=|x:f64|{let q=1.0+x*x;1.0/(q*q*q*q)};
    let s=parallel(filters,||(),|_,i|{
        let fr:Vec<f64>=f.iter().map(|v|(v-f[i])/bw[i]).collect();
        let (mut aex,mut ain)=(0.0,0.0);
        for v in &fr {aex+=area(v/excitation);ain+=area(v/inhibition)}
        let weight:Vec<f64>=fr.iter().map(|v|area(v/excitation)/aex-area(v/inhibition)/ain).collect();
        (0..nt).map(|j|{let a:f64=y.iter().zip(&weight).map(|(y,w)|y[j]*w).sum();if a>0.0 {a} else {0.0}}).collect::<Vec<f64>>()
    });
    Ok(Spinet{grid,y1,dy,y,s})
}

/// SPINET_to_Pitch.
pub fn spinet_to_pitch(me:&Spinet,slope:f64,ceiling:f64,most:usize)->Result<Pitch,String>{
    const PPO:f64=48.0;
    let ny=me.s.len();
    let hz=|i:usize|erb_to_hertz(me.y1+i as f64*me.dy);
    let (low,high)=(hz(0),hz(ny-1));
    let (fmin,fmax)=(log2(low),log2(high));
    let points=(fmax-fmin)*PPO;
    let df=(fmax-fmin)/(points-1.0);
    if !(points.floor()>1.0) {return Err("El intervalo de frecuencias es demasiado pequeño.".into())}
    if low>=ceiling {return Err("La frecuencia central del filtro más bajo debe ser menor que el techo.".into())}
    let points=points.floor() as usize;
    let harmonics=(high/low).floor() as usize;
    let fl:Vec<f64>=(0..ny).map(|i|log2(hz(i))).collect();
    let power:Vec<f64>=(0..me.grid.nx).map(|j|me.s.iter().map(|r|r[j]).sum()).collect();
    let top=power.iter().fold(0.0f64,|a,b|a.max(*b));
    if top==0.0 {return Err("El sonido no puede tener todas las amplitudes a cero.".into())}
    let mut strongest=0.0;
    let mut list:Vec<Frame>=parallel(me.grid.nx,||(),|_,j|{
        let y:Vec<f64>=me.s.iter().map(|r|r[j]).collect();
        let second=spline(&fl,&y);
        let pitch:Vec<f64>=(0..points).map(|k|spline_at(&fl,&y,&second,fmin+k as f64*df)).collect();
        let mut sum=vec![0.0;points];
        for m in 1..=harmonics {
            let hm=1.0-slope*log2(m as f64);
            let shift=(PPO*log2(m as f64)).floor() as usize;
            for k in shift..points {if pitch[k]>0.0 {sum[k-shift]+=pitch[k]*hm}}
        }
        let mut frame=Frame{intensity:power[j]/top,candidates:Vec::new()};
        frame.add(0.0,0.0,most);
        let mut local=0.0f64;
        peaks(&sum,fmin,df,|f,v|{local=local.max(v);frame.add(f,v,most)});
        (frame,local)
    }).into_iter().map(|(f,v)|{if v>strongest {strongest=v} f}).collect();
    for f in &mut list {let (_,v)=f.best();f.resize_strengths(v/strongest,0.45)}
    Ok(Pitch{grid:me.grid.clone(),ceiling,frames:list})
}

/// Sound_to_Pitch_SPINET. Valores iniciales de Praat: 0.005, 0.040, 70, 5000, 250, 500, 15.
pub fn sound_to_pitch_spinet(me:&Sound,dt:f64,window:f64,fmin:f64,fmax:f64,filters:usize,ceiling:f64,most:usize)->Result<Pitch,String>{
    spinet_to_pitch(&sound_to_spinet(me,dt,window,fmin,fmax,filters,0.4,0.6)?,0.15,ceiling,most)
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn finds_the_missing_fundamental(){
        let x:Vec<f64>=(0..16000).map(|i|{let t=i as f64/16000.0;(3..8).map(|k|(2.0*PI*150.0*k as f64*t).sin()).sum::<f64>()*0.1}).collect();
        let z=[&x[..]];
        let s=Sound::new(&z,16000.0).unwrap();
        let p=sound_to_pitch_shs(&s,&ShsSettings::default()).unwrap();
        let f=p.value(p.frames.len() as isize/2);
        assert!((f-150.0).abs()<3.0,"{f}");
        assert!(sound_to_pitch_shs(&s,&ShsSettings{ceiling:2000.0,..Default::default()}).is_err());
    }
}
