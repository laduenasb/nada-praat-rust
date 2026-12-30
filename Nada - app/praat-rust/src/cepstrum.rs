// SPDX-License-Identifier: GPL-3.0-or-later
// Direct Rust translation, 2026-12-26, from Praat 7.0.04, praat/praat 8909a1f7e79738ce815e0171ad3685bdfc9f5ef7.
// LPC/Sound_to_PowerCepstrogram.cpp, LPC/PowerCepstrogram.cpp y LPC/PowerCepstrum.cpp, David Weenink:
//   cepstrograma, suavizado rectangular, recta de tendencia, pico y CPPS.
// dwtools/SoundFrames.cpp, David Weenink: cuadros y ventana gaussiana 2. dwsys/SlopeSelector.cpp: rectas robustas.
// See COPYING.
//
// Praat busca la mediana de todas las pendientes con una selección aleatoria (getKth_TheilSen). Aquí se usa la
// variante exacta del mismo archivo, slopeQuantile_orderNSquaredWithBuffer, que no depende del azar.
use super::{Sound,num::*,formant::{pre_emphasize,resample}};
use rustfft::FftPlanner;

/// Un cuadro por fila; la quefrencia k está en k*dq.
pub struct PowerCepstrogram{pub grid:Grid,pub nq:usize,pub dq:f64,pub frames:Vec<Vec<f64>>}

#[derive(Clone,Copy,PartialEq,Debug)]
pub enum Trend{Linear,ExponentialDecay}
/// "Robust", "Least squares", "Robust slow" y "Robust (Siegel)".
#[derive(Clone,Copy,PartialEq,Debug)]
pub enum Fit{TheilIncomplete,LeastSquares,TheilComplete,Siegel}

#[derive(Clone,Copy,Debug)]
pub struct CppsSettings{
    pub subtract_trend:bool,pub time_window:f64,pub quefrency_window:f64,pub floor:f64,pub ceiling:f64,
    pub peak:Peak,pub qmin:f64,pub qmax:f64,pub trend:Trend,pub fit:Fit
}
impl Default for CppsSettings{
    fn default()->Self{Self{subtract_trend:true,time_window:0.02,quefrency_window:0.0005,floor:60.0,ceiling:330.0,
        peak:Peak::Parabolic,qmin:0.001,qmax:0.0,trend:Trend::Linear,fit:Fit::TheilComplete}}
}

/// Sound_to_PowerCepstrogram. Valores iniciales de Praat: 60, 0.002, 5000, 50.
pub fn sound_to_power_cepstrogram(me:&Sound,floor:f64,dt:f64,maximum:f64,pre_emphasis:f64)->Result<PowerCepstrogram,String>{
    if ![floor,dt,maximum,pre_emphasis].iter().all(|v|v.is_finite()&&*v>0.0) {return Err("Parámetros de cepstro inválidos.".into())}
    let width=2.0*(3.0/floor);
    let duration=me.dx*me.nx as f64;
    if duration<width {return Err(format!("El sonido debe durar más de {width:.3} s."))}
    let nyquist=0.5/me.dx;
    let mut input=if (maximum/nyquist-1.0).abs()<1e-12 {OwnedSound::copy(me)} else {resample(me,maximum*2.0,50)?};
    pre_emphasize(&mut input,pre_emphasis);
    input.with(|x|{
        let (n,t1)=frames(x,width.min(duration),dt,"El sonido es más corto que la ventana.")?;
        let size=(width/x.dx+0.5).floor() as usize;
        let nfft=size.next_power_of_two().max(2);
        let nq=nfft/2+1;
        let grid=Grid{xmin:me.xmin,xmax:me.xmax,nx:n,dx:dt,x1:t1};
        let edge=(-12.0f64).exp();
        let window:Vec<f64>=(1..=size).map(|i|{let p=(i as f64-0.5*(size+1) as f64)/size as f64;((-48.0*p*p).exp()-edge)*(1.0/(1.0-edge))}).collect();
        let mut planner=FftPlanner::new();
        let (forward,backward)=(planner.plan_fft_forward(nfft),planner.plan_fft_inverse(nfft));
        let scaling=1.0/(x.dx*nfft as f64);
        let power=2.0*x.dx*x.dx/x.z.len() as f64;
        let g=x.grid();
        let list=parallel(n,||vec![C::default();nfft],|d,k|{
            let start=g.nearest(grid.x(k as isize+1)-0.5*width);
            let mut spectrum=vec![0.0;nq];
            for z in x.z {
                let frame:Vec<f64>=(0..size as isize).map(|i|{let s=start+i;if s>0&&s<=x.nx as isize {z[s as usize-1]} else {0.0}}).collect();
                let mean=frame.iter().sum::<f64>()/size as f64;
                for (v,(a,w)) in d.iter_mut().zip(frame.iter().zip(&window)) {*v=C::new((a-mean)*w,0.0)}
                d[size..].fill(C::default());
                forward.process(d);
                for (s,v) in spectrum.iter_mut().zip(&*d) {*s+=v.norm_sqr()}
            }
            for (i,s) in spectrum.iter().enumerate() {
                let v=C::new((s*power+1e-300).ln(),0.0);
                d[i]=v;
                if i>0 {d[nfft-i]=v}
            }
            backward.process(d);
            d[..nq].iter().map(|v|(v.re*scaling)*(v.re*scaling)).collect::<Vec<f64>>()
        });
        Ok(PowerCepstrogram{grid,nq,dq:1.0/(2.0*maximum),frames:list})
    })
}

fn db(v:f64)->f64{10.0*(v+1e-30).log10()}

// structPowerCepstrumWorkspace: parte del ajuste. Devuelve (pendiente, ordenada).
struct Line{first:usize,x:Vec<f64>,fit:Fit}
impl Line{
    fn new(q:&Grid,s:&CppsSettings)->Result<Self,String>{
        let (a,b)=if s.qmin>=s.qmax {(q.xmin,q.xmax)} else {(s.qmin,s.qmax)};
        if a<q.xmin||b>q.xmax {return Err("El intervalo de quefrencia está fuera del dominio.".into())}
        let (first,last)=q.window(a,b).ok_or("No hay puntos en el intervalo de quefrencia.")?;
        let first=first.max(2);
        if last-first+1<=2 {return Err("Hay muy pocos puntos en el intervalo de quefrencia.".into())}
        let x=(first..=last).map(|i|{let v=q.x(i);if s.trend==Trend::ExponentialDecay {v.ln()} else {v}}).collect();
        Ok(Self{first:first as usize,x,fit:s.fit})
    }
    fn fit(&self,dbs:&[f64],buffer:&mut Vec<f64>)->(f64,f64){
        let x=&self.x;
        let n=x.len();
        let y=&dbs[self.first-1..self.first-1+n];
        buffer.clear();
        let slope=match self.fit{
            Fit::LeastSquares=>{
                let (xsum,ysum)=(x.iter().sum::<f64>(),y.iter().sum::<f64>());
                let mean=xsum/n as f64;
                let (mut variance,mut slope)=(0.0,0.0);
                for (a,b) in x.iter().zip(y) {let t=a-mean;variance+=t*t;slope+=t*b}
                slope/=variance;
                return (slope,(ysum-xsum*slope)/n as f64)
            }
            Fit::TheilIncomplete=>{
                let half=n/2;
                let second=half+n%2;
                buffer.extend((0..half).map(|i|(y[second+i]-y[i])/(x[second+i]-x[i])));
                quantile(buffer,0.5)
            }
            Fit::TheilComplete=>{
                for i in 0..n-1 {buffer.extend((i+1..n).map(|j|(y[j]-y[i])/(x[j]-x[i])))}
                quantile(buffer,0.5)
            }
            Fit::Siegel=>{
                let mut medians:Vec<f64>=(0..n).map(|i|{
                    buffer.clear();
                    buffer.extend((0..n).filter(|&j|j!=i).map(|j|(y[i]-y[j])/(x[i]-x[j])));
                    quantile(buffer,0.5)
                }).collect();
                // En getSlope_Siegel la vista siegelMedians tiene n-1 elementos: la última mediana no entra.
                quantile(&mut medians[..n-1],0.5)
            }
        };
        buffer.clear();
        buffer.extend(x.iter().zip(y).map(|(a,b)|b-slope*a));
        (slope,quantile(buffer,0.5))
    }
}

fn relative(x:f64,y:f64)->f64{if x==0.0||y==0.0 {x-y} else {(x-y)/x.abs()}}
fn greater(x:f64,y:f64)->bool{relative(x,y)>1e-12}
fn greater_or_equal(x:f64,y:f64)->bool{relative(x,y)>-1e-12}

// Vector_getMaximumAndX_twoSideApproach. Devuelve (máximo, posición).
fn maximum(y:&[f64],q:&Grid,mut xmin:f64,mut xmax:f64,peak:Peak,from_end:bool)->(f64,f64){
    if xmin>=xmax {xmin=q.xmin;xmax=q.xmax}
    let Some((mut a,mut b))=q.window(xmin,xmax) else {
        let at=|x:f64|if x<q.xmin||x>q.xmax {f64::NAN} else if peak==Peak::None {y[(q.nearest(x).clamp(1,q.nx as isize)-1) as usize]}
            else {q.value_at(x,|i|if i<1||i>q.nx as isize {f64::NAN} else {y[i as usize-1]})};
        let (l,r)=(at(xmin),at(xmax));
        return (l.max(r),if l==r {(xmin+xmax)/2.0} else if l>r {xmin} else {xmax})
    };
    let v=|i:isize|y[i as usize-1];
    let (mut best,mut x)=(v(a),a as f64);
    if v(b)>best {best=v(b);x=b as f64}
    if a==1 {a+=1}
    if b==q.nx as isize {b-=1}
    let mut test=|i:isize,before:isize,after:isize|if greater(v(i),v(before))&&greater_or_equal(v(i),v(after)) {
        let (real,height)=improve_maximum(y,i as usize,peak);
        if height>best {best=height;x=real}
    };
    if from_end {for i in (a..=b).rev() {test(i,i+1,i-1)}} else {for i in a..=b {test(i,i-1,i+1)}}
    (best,(q.x1+(x-1.0)*q.dx).max(xmin).min(xmax))
}

// getPeakAndPosition: el máximo se busca desde los dos lados por si la cima es plana.
fn peak_and_position(y:&[f64],q:&Grid,s:&CppsSettings)->(f64,f64){
    let (qmin,qmax)=(1.0/s.ceiling,1.0/s.floor);
    let (height,x)=maximum(y,q,qmin,qmax,s.peak,false);
    let (_,xr)=maximum(y,q,qmin,qmax,s.peak,true);
    let (i,r)=(q.index(x) as isize,q.index(xr) as isize);
    if i!=r&&r-i<=5 {(y[i as usize-1],q.x1+(0.5*(i+r) as f64-1.0)*q.dx)} else {(height,x)}
}

#[derive(Clone,Copy,Debug)]
pub struct Cpp{pub slope:f64,pub intercept:f64,pub peak:f64,pub quefrency:f64,pub cpp:f64}

impl PowerCepstrogram{
    fn quefrencies(&self)->Grid{Grid{xmin:0.0,xmax:(self.nq-1) as f64*self.dq,nx:self.nq,dx:self.dq,x1:0.0}}

    /// PowerCepstrogram_subtractTrend.
    pub fn subtract_trend(&self,s:&CppsSettings)->Result<Self,String>{
        let q=self.quefrencies();
        let line=Line::new(&q,s)?;
        let frames=parallel(self.frames.len(),Vec::new,|buffer,k|{
            let dbs:Vec<f64>=self.frames[k].iter().map(|v|db(*v)).collect();
            let (slope,intercept)=line.fit(&dbs,buffer);
            dbs.iter().enumerate().map(|(j,v)|{
                let x=if s.trend==Trend::ExponentialDecay {(if j==0 {0.5*q.dx} else {j as f64*q.dx}).ln()} else {j as f64*q.dx};
                ((v-(slope*x+intercept)).max(0.0)*std::f64::consts::LN_10/10.0).exp()
            }).collect()
        });
        Ok(Self{frames,..*self})
    }

    /// PowerCepstrogram_smoothRectangular: medias en el tiempo y después en la quefrencia.
    pub fn smooth(&self,time_window:f64,quefrency_window:f64)->Self{
        let mut frames=self.frames.clone();
        if (time_window/self.grid.dx).floor()>1.0 {
            frames=parallel(frames.len(),||(),|_,k|{
                let mid=self.grid.x(k as isize+1);
                (0..self.nq).map(|j|self.grid.mean(mid-0.5*time_window,mid+0.5*time_window,|i|self.frames[i as usize-1][j])).collect()
            });
        }
        if (quefrency_window/self.dq).floor()>1.0 {
            let q=self.quefrencies();
            frames=parallel(frames.len(),||(),|_,k|(1..=self.nq as isize).map(|j|{
                let mid=q.x(j);
                q.mean(mid-0.5*quefrency_window,mid+0.5*quefrency_window,|i|frames[k][i as usize-1])
            }).collect());
        }
        Self{frames,..*self}
    }

    /// PowerCepstrogram_into_Matrix_CPP: una medida por cuadro.
    pub fn cpp(&self,s:&CppsSettings)->Result<Vec<Cpp>,String>{
        if !(s.floor>0.0&&s.ceiling>s.floor&&s.ceiling.is_finite()) {return Err("El intervalo de altura del pico es inválido.".into())}
        let q=self.quefrencies();
        let line=Line::new(&q,s)?;
        Ok(parallel(self.frames.len(),Vec::new,|buffer,k|{
            let dbs:Vec<f64>=self.frames[k].iter().map(|v|db(*v)).collect();
            let (slope,intercept)=line.fit(&dbs,buffer);
            let (peak,quefrency)=peak_and_position(&dbs,&q,s);
            let x=if s.trend==Trend::ExponentialDecay {quefrency.ln()} else {quefrency};
            Cpp{slope,intercept,peak,quefrency,cpp:peak-(slope*x+intercept)}
        }))
    }

    /// PowerCepstrogram_getCPPS, en dB.
    pub fn cpps(&self,s:&CppsSettings)->Result<f64,String>{
        let flat;
        let source=if s.subtract_trend {flat=self.subtract_trend(s)?;&flat} else {self};
        let list=source.smooth(s.time_window,s.quefrency_window).cpp(s)?;
        Ok(list.iter().map(|c|c.cpp).sum::<f64>()/list.len() as f64)
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    fn cpps(x:&[f64],s:&CppsSettings)->f64{
        let z=[x];
        let sound=Sound::new(&z,16000.0).unwrap();
        sound_to_power_cepstrogram(&sound,60.0,0.01,5000.0,50.0).unwrap().cpps(s).unwrap()
    }
    #[test]fn pulses_stand_out_over_noise(){
        let mut seed=1u32;
        let noise:Vec<f64>=(0..16000).map(|_|{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);seed as f64/u32::MAX as f64-0.5}).collect();
        let pulses:Vec<f64>=noise.iter().enumerate().map(|(i,v)|v*0.001+if i%100==0 {1.0} else {0.0}).collect();
        for fit in [Fit::TheilIncomplete,Fit::LeastSquares,Fit::TheilComplete,Fit::Siegel] {
            let s=CppsSettings{fit,..Default::default()};
            assert!(cpps(&pulses,&s)>cpps(&noise,&s)+5.0,"{fit:?}");
        }
    }
}
