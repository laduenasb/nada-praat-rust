// SPDX-License-Identifier: GPL-3.0-or-later
// Direct Rust translation, 2026-12-26, from Praat 7.0.04, praat/praat 8909a1f7e79738ce815e0171ad3685bdfc9f5ef7.
// melder/NUMinterpol.cpp (c) 1992-2008,2011,2012,2014,2015,2017,2018,2020 Paul Boersma:
//   NUM_interpolate_sinc, NUMimproveExtremum.
// dwsys/NUM2.cpp, David Weenink: NUMminimize_brent.
// fon/Sampled.h, fon/Sampled.cpp, Paul Boersma: índices, ventanas, valores y media de una serie.
// fon/Sound_and_Spectrum.cpp, Paul Boersma: Sound_to_Spectrum y Spectrum_to_Sound. See COPYING.
//
// Los índices públicos cuentan desde 1, como en Praat. La FFT es rustfft y el reparto en hilos es propio.
use super::{Sound,PI};
use rustfft::{num_complex::Complex,FftPlanner};
pub(crate) type C=Complex<f64>;

/// NUMfpp -> eps: dlamch ("Epsilon"), error relativo de redondeo.
pub(crate) const EPS:f64=f64::EPSILON*0.5;

/// Sonido con muestras propias, para los resultados de filtrar o remuestrear.
#[derive(Clone)]
pub struct OwnedSound{pub xmin:f64,pub xmax:f64,pub dx:f64,pub x1:f64,pub z:Vec<Vec<f64>>}
impl OwnedSound{
    pub fn copy(me:&Sound)->Self{Self{xmin:me.xmin,xmax:me.xmax,dx:me.dx,x1:me.x1,z:me.z.iter().map(|c|c.to_vec()).collect()}}
    pub fn with<R>(&self,f:impl FnOnce(&Sound)->R)->R{
        let refs:Vec<&[f64]>=self.z.iter().map(|c|&c[..]).collect();
        f(&Sound{xmin:self.xmin,xmax:self.xmax,dx:self.dx,x1:self.x1,z:&refs,nx:self.z[0].len()})
    }
}

/// Rejilla de Praat: el elemento i, desde 1, está en x1+(i-1)*dx.
#[derive(Clone,Copy,Debug)]
pub struct Grid{pub xmin:f64,pub xmax:f64,pub nx:usize,pub dx:f64,pub x1:f64}
impl Grid{
    // Fusionado, como el ejecutable de Windows: decide a qué muestra va un empate.
    pub fn x(&self,i:isize)->f64{((i-1) as f64).mul_add(self.dx,self.x1)}
    pub(crate) fn index(&self,x:f64)->f64{(x-self.x1)/self.dx+1.0}
    pub(crate) fn low(&self,x:f64)->isize{self.index(x).floor() as isize}
    pub(crate) fn high(&self,x:f64)->isize{self.index(x).ceil() as isize}
    pub(crate) fn nearest(&self,x:f64)->isize{(self.index(x)+0.5).floor() as isize}
    /// Sampled_getWindowSamples. None si no hay ninguna muestra.
    pub(crate) fn window(&self,xmin:f64,xmax:f64)->Option<(isize,isize)>{
        let a=1.0+((xmin-self.x1)/self.dx).ceil();
        let b=1.0+((xmax-self.x1)/self.dx).floor();
        let a=if a<1.0 {1} else {a as isize};
        let b=if b>self.nx as f64 {self.nx as isize} else {b as isize};
        (a<=b).then_some((a,b))
    }
    /// Sampled_getValueAtX con interpolación lineal. NaN equivale a "undefined".
    pub(crate) fn value_at(&self,x:f64,v:impl Fn(isize)->f64)->f64{
        if !(x>=self.xmin&&x<=self.xmax) {return f64::NAN}
        let real=self.index(x);
        let left=real.floor() as isize;
        let mut phase=real-left as f64;
        let (near,far)=if phase<0.5 {(left,left+1)} else {phase=1.0-phase;(left+1,left)};
        let n=self.nx as isize;
        if near<1||near>n {return f64::NAN}
        let a=v(near);
        if a.is_nan()||far<1||far>n {return a}
        let b=v(far);
        if b.is_nan() {a} else {a+phase*(b-a)}
    }
    /// getSumAndDefinitionRange + Sampled_getMean, interpolando y con todos los valores definidos.
    pub(crate) fn mean(&self,mut xmin:f64,mut xmax:f64,v:impl Fn(isize)->f64)->f64{
        if xmin>=xmax {xmin=self.xmin;xmax=self.xmax}
        xmin=xmin.max(self.xmin);xmax=xmax.min(self.xmax);
        if xmax<=xmin {return f64::NAN}
        let n=self.nx as isize;
        let at=|i:isize|if i<1||i>n {None} else {Some(v(i))};
        let (mut sum,mut range)=(0.0,0.0);
        if let Some((a,b))=self.window(xmin,xmax) {
            let left_edge=self.x1-0.5*self.dx;
            let right_edge=left_edge+self.nx as f64*self.dx;
            for i in a..=b {range+=1.0;sum+=v(i)}
            if xmin>left_edge {
                let mut phase=(self.x(a)-xmin)/self.dx;
                let right=v(a);
                range-=0.5;sum-=0.5*right;
                if let Some(left)=at(a-1) {
                    range+=phase;sum+=phase*(right+0.5*phase*(left-right));
                } else {phase=phase.min(0.5);range+=phase;sum+=phase*right}
            }
            if xmax<right_edge {
                let mut phase=(xmax-self.x(b))/self.dx;
                let left=v(b);
                range-=0.5;sum-=0.5*left;
                if let Some(right)=at(b+1) {
                    range+=phase;sum+=phase*(left+0.5*phase*(right-left));
                } else {phase=phase.min(0.5);range+=phase;sum+=phase*left}
            }
            sum/range
        } else {
            // Ningún centro entre xmin y xmax: media de los dos valores interpolados.
            let i=self.low(xmin);
            let line=|x:f64|{let p=(x-self.x(i))/self.dx;match (at(i),at(i+1)) {
                (Some(l),Some(r))=>l+p*(r-l),(Some(l),None)=>l,(None,Some(r))=>r,_=>f64::NAN}};
            0.5*(line(xmin)+line(xmax))
        }
    }
}
impl<'a> Sound<'a>{
    pub(crate) fn grid(&self)->Grid{Grid{xmin:self.xmin,xmax:self.xmax,nx:self.nx,dx:self.dx,x1:self.x1}}
    /// Sampled_getValueAtSample (me, i, Sound_LEVEL_MONO, 0): media de los canales.
    pub(crate) fn mono(&self,i:isize)->f64{
        if i<1||i>self.nx as isize {return f64::NAN}
        let k=i as usize-1;
        if self.z.len()==1 {self.z[0][k]} else {self.z.iter().map(|c|c[k]).sum::<f64>()/self.z.len() as f64}
    }
}

/// NUM_interpolate_sinc. `y` se indexa desde 1; `x` es real.
pub fn interpolate_sinc(y:&[f64],x:f64,max_depth:usize)->f64{
    let size=y.len();
    if size<1 {return f64::NAN}
    if x<1.0 {return y[0]}
    if x>size as f64 {return y[size-1]}
    let midleft=x.floor() as usize;
    let midright=midleft+1;
    if x==midleft as f64 {return y[midleft-1]}
    let depth=max_depth.min(midright-1).min(size-midleft);
    if depth==0 {return y[(x+0.5).floor() as usize-1]}
    let (yl,yr)=(y[midleft-1],y[midright-1]);
    let f=x-midleft as f64;
    if depth==1 {return yl+f*(yr-yl)}
    if depth==2 {
        let dyl=0.5*(yr-y[midleft-2]);
        let dyr=0.5*(y[midright]-yl);
        let (fil,fir)=(f,midright as f64-x);
        return yl*fir+yr*fil-fil*fir*(0.5*(dyr-dyl)+(fil-0.5)*(dyl+dyr-2.0*(yr-yl)))
    }
    let window_depth=depth as f64+0.5;
    let step=PI/window_depth;
    let (sin_step,cos_step)=step.sin_cos();
    let half=|first:f64,values:&mut dyn Iterator<Item=f64>|{
        let mut result=0.0;
        let mut phase=PI*first;
        let mut half_sin=0.5*phase.sin();
        let (mut s,mut c)=(phase/window_depth).sin_cos();
        for v in values {
            result+=v*(half_sin/phase*(1.0+c));
            phase+=PI;
            half_sin=-half_sin;
            let next=c*sin_step+s*cos_step;
            c=c*cos_step-s*sin_step;
            s=next;
        }
        result
    };
    // left = midright-depth .. midleft hacia atrás; midright .. midleft+depth hacia delante.
    half(f,&mut y[midright-depth-1..midleft].iter().rev().copied())
        +half(midright as f64-x,&mut y[midright-1..midleft+depth].iter().copied())
}

/// NUMminimize_brent. Devuelve (x, f(x)).
pub fn minimize_brent(f:impl Fn(f64)->f64,mut a:f64,mut b:f64,tol:f64)->(f64,f64){
    let golden=1.0-0.618_033_988_749_894_8;
    let sqrt_epsilon=EPS.sqrt();
    let mut v=a+golden*(b-a);
    let mut fv=f(v);
    let (mut x,mut w,mut fx,mut fw)=(v,v,fv,fv);
    for _ in 0..60 {
        let middle=(a+b)/2.0;
        let tol_act=sqrt_epsilon*x.abs()+tol/3.0;
        let range=b-a;
        if (x-middle).abs()+range/2.0<=2.0*tol_act {return (x,fx)}
        let mut new_step=golden*(if x<middle {b-x} else {a-x});
        if (x-w).abs()>=tol_act {
            let t=(x-w)*(fx-fv);
            let mut q=(x-v)*(fx-fw);
            let mut p=(x-v)*q-(x-w)*t;
            q=2.0*(q-t);
            if q>0.0 {p=-p} else {q=-q}
            if p.abs()<(new_step*q).abs()&&p>q*(a-x+2.0*tol_act)&&p<q*(b-x-2.0*tol_act) {new_step=p/q}
        }
        if new_step.abs()<tol_act {new_step=if new_step>0.0 {tol_act} else {-tol_act}}
        let t=x+new_step;
        let ft=f(t);
        if ft<=fx {
            if t<x {b=x} else {a=x}
            v=w;w=x;x=t;fv=fw;fw=fx;fx=ft;
        } else {
            if t<x {a=t} else {b=t}
            if ft<=fw||w==x {v=w;w=t;fv=fw;fw=ft}
            else if ft<=fv||v==x||v==w {v=t;fv=ft}
        }
    }
    (x,fx)
}

/// kVector_peakInterpolation.
#[derive(Clone,Copy,PartialEq,Debug)]
pub enum Peak{None,Parabolic,Cubic,Sinc70,Sinc700}

/// NUMimproveMaximum. Devuelve (posición real, altura).
pub fn improve_maximum(y:&[f64],mid:usize,peak:Peak)->(f64,f64){
    if mid<=1 {return (1.0,y[0])}
    if mid>=y.len() {return (y.len() as f64,y[y.len()-1])}
    let m=y[mid-1];
    let depth=match peak{
        Peak::None=>return (mid as f64,m),
        Peak::Parabolic=>{
            let dy=0.5*(y[mid]-y[mid-2]);
            let d2y=(m-y[mid-2])+(m-y[mid]);
            return (mid as f64+dy/d2y,m+0.5*dy*dy/d2y)
        }
        Peak::Cubic=>2,Peak::Sinc70=>70,Peak::Sinc700=>700
    };
    let (x,v)=minimize_brent(|x|-interpolate_sinc(y,x,depth),mid as f64-1.0,mid as f64+1.0,1e-10);
    (x,-v)
}

/// Sampled_shortTermAnalysis: número de cuadros y centro del primero.
pub(crate) fn frames(sound:&Sound,window:f64,step:f64,error:&'static str)->Result<(usize,f64),String>{
    super::short_term_analysis(sound,window,step).map_err(|_|error.into())
}

/// Reparte los índices 0..n entre hilos y devuelve los resultados en orden.
pub(crate) fn parallel<S,T:Send>(n:usize,start:impl Fn()->S+Sync,work:impl Fn(&mut S,usize)->T+Sync)->Vec<T>{
    let threads=std::thread::available_parallelism().map_or(1,|v|v.get()).min(n.div_ceil(5)).max(1);
    let size=n.div_ceil(threads).max(1);
    let (start,work)=(&start,&work);
    std::thread::scope(|scope|{
        let jobs:Vec<_>=(0..n).step_by(size).map(|a|scope.spawn(move||{
            let mut state=start();
            (a..(a+size).min(n)).map(|i|work(&mut state,i)).collect::<Vec<_>>()
        })).collect();
        jobs.into_iter().flat_map(|j|j.join().expect("hilo de análisis")).collect()
    })
}

/// Espectro de un canal, frecuencias 0..=Nyquist, escalado con dx como Sound_to_Spectrum.
pub struct Spectrum{pub dx:f64,pub samples:usize,pub z:Vec<C>}

/// Sound_to_Spectrum. Promedia los canales. Con `fast` rellena con ceros hasta una potencia de dos.
pub fn sound_to_spectrum(me:&Sound,fast:bool)->Spectrum{
    let n=if fast {me.nx.next_power_of_two()} else {me.nx};
    let mut data:Vec<C>=(1..=me.nx as isize).map(|i|C::new(me.mono(i),0.0)).collect();
    data.resize(n,C::default());
    FftPlanner::new().plan_fft_forward(n).process(&mut data);
    data.truncate(n/2+1);
    for v in &mut data {*v*=me.dx}
    Spectrum{dx:1.0/(me.dx*n as f64),samples:n,z:data}
}

/// Spectrum_to_Sound: las muestras, sin recortar el relleno.
pub fn spectrum_to_samples(me:&Spectrum)->Vec<f64>{
    let n=me.samples;
    let mut data=me.z.clone();
    data.resize(n,C::default());
    for i in 1..n.div_ceil(2) {data[n-i]=data[i].conj()}
    FftPlanner::new().plan_fft_inverse(n).process(&mut data);
    data.iter().map(|v|v.re*me.dx).collect()
}

/// num::NUMquantile_e. Reordena `a`.
pub(crate) fn quantile(a:&mut [f64],factor:f64)->f64{
    let n=a.len();
    if n==0 {return f64::NAN}
    if n==1 {return a[0]}
    let place=factor*n as f64+0.5;
    let left=(place.floor() as usize).clamp(1,n-1);
    let (_,kth,rest)=a.select_nth_unstable_by(left-1,f64::total_cmp);
    let l=*kth;
    let r=rest.iter().copied().fold(f64::INFINITY,f64::min);
    if l==r {l} else {l+(place-left as f64)*(r-l)}
}
