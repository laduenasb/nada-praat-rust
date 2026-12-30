// SPDX-License-Identifier: GPL-3.0-or-later
// Direct Rust translation, 2026-12-26, from Praat 7.0.04, praat/praat 8909a1f7e79738ce815e0171ad3685bdfc9f5ef7.
// fon/Sound_to_Formant.cpp, Paul Boersma: ruta de Burg, Formant_sort.
// fon/Sound.cpp, Paul Boersma: Sound_upsample, Sound_resample, Sound_preEmphasize_inplace.
// dwsys/NUM2.cpp, VECburg; dwsys/Roots.cpp y Polynomial.cpp, David Weenink: raíces y su afinado.
// external/clapack, dlahqr, dlarfg y dlanv2 de LAPACK (Univ. of Tennessee, licencia BSD), solo valores propios.
// See COPYING.
use super::{Sound,PI,num::*};
use rustfft::FftPlanner;

const TURN:usize=1000; // antiTurnAround

/// Sound_upsample: duplica la frecuencia de muestreo.
pub fn upsample(me:&Sound)->OwnedSound{
    let nfft=(me.nx+2*TURN).next_power_of_two();
    let dx=me.dx/2.0;
    let mut planner=FftPlanner::new();
    let (forward,backward)=(planner.plan_fft_forward(nfft),planner.plan_fft_inverse(2*nfft));
    let z=me.z.iter().map(|channel|{
        let mut d=vec![C::default();nfft];
        for (v,&x) in d[TURN..].iter_mut().zip(*channel) {v.re=x}
        forward.process(&mut d);
        // En el orden empaquetado de Praat: [1]=DC, [2]=Nyquist, [2k+1]=re k, [2k+2]=im k.
        let imin=(nfft as f64*0.95).floor() as usize;
        let taper=|i:usize|if i>imin {(nfft-i) as f64/(nfft-imin) as f64} else {1.0};
        let mut out=vec![C::default();2*nfft];
        out[0]=d[0];
        for k in 1..nfft/2 {
            let v=C::new(d[k].re*taper(2*k+1),d[k].im*taper(2*k+2));
            out[k]=v;
            out[2*nfft-k]=v.conj();
        }
        backward.process(&mut out);
        out[2*TURN..2*TURN+2*me.nx].iter().map(|v|v.re/nfft as f64).collect()
    }).collect();
    OwnedSound{xmin:me.xmin,xmax:me.xmax,dx,x1:me.x1-0.5*(me.dx-dx),z}
}

/// Sound_resample.
pub fn resample(me:&Sound,rate:f64,precision:usize)->Result<OwnedSound,String>{
    let upfactor=rate*me.dx;
    if (upfactor-2.0).abs()<1e-6 {return Ok(upsample(me))}
    if (upfactor-1.0).abs()<1e-6 {return Ok(OwnedSound::copy(me))}
    let n=((me.xmax-me.xmin)*rate+0.5).floor();
    if !(n>=1.0&&n<1e9) {return Err("El sonido remuestreado no tendría una longitud válida.".into())}
    let n=n as usize;
    let grid=Grid{xmin:me.xmin,xmax:me.xmax,nx:n,dx:1.0/rate,x1:0.5*(me.xmin+me.xmax-(n-1) as f64/rate)};
    let mut source=OwnedSound::copy(me);
    if upfactor<1.0 {
        let nfft=(me.nx+2*TURN).next_power_of_two();
        let mut planner=FftPlanner::new();
        let (forward,backward)=(planner.plan_fft_forward(nfft),planner.plan_fft_inverse(nfft));
        let first=((upfactor*nfft as f64).floor() as usize).max(1); // primer elemento empaquetado que se anula
        for channel in &mut source.z {
            let mut d=vec![C::default();nfft];
            for (v,&x) in d[TURN..].iter_mut().zip(&*channel) {v.re=x}
            forward.process(&mut d);
            for k in 1..nfft/2 {
                if 2*k+1>=first {d[k].re=0.0}
                if 2*k+2>=first {d[k].im=0.0}
                d[nfft-k]=d[k].conj();
            }
            d[nfft/2]=C::default();
            if first<=1 {d[0]=C::default()}
            backward.process(&mut d);
            for (x,v) in channel.iter_mut().zip(&d[TURN..]) {*x=v.re/nfft as f64}
        }
    }
    let from=me.grid();
    let z=source.z.iter().map(|y|parallel(n,||(),|_,i|{
        let index=from.index(grid.x(i as isize+1));
        if precision<=1 {
            let left=index.floor();
            let f=index-left;
            if left<1.0||left>=me.nx as f64 {0.0} else {(1.0-f)*y[left as usize-1]+f*y[left as usize]}
        } else {interpolate_sinc(y,index,precision)}
    })).collect();
    Ok(OwnedSound{xmin:me.xmin,xmax:me.xmax,dx:grid.dx,x1:grid.x1,z})
}

/// Sound_preEmphasize_inplace.
pub fn pre_emphasize(me:&mut OwnedSound,cutoff:f64){
    let factor=(-2.0*PI*cutoff*me.dx).exp();
    if factor==0.0 {return}
    for s in &mut me.z {for i in (1..s.len()).rev() {s[i]-=factor*s[i-1]}}
}

/// VECburg: coeficientes de predicción de orden m.
pub fn burg(x:&[f64],m:usize)->Vec<f64>{
    let n=x.len();
    let mut a=vec![0.0;m];
    if n<=2 {a[0]=-1.0;return a}
    if x.iter().map(|v|v*v).sum::<f64>()<=0.0 {return a}
    let mut b1=x[..n-1].to_vec();
    let mut b2=x[1..].to_vec();
    let mut aa=vec![0.0;m];
    for i in 1..=m {
        let (mut num,mut denum)=(0.0,0.0);
        for (p,q) in b1[..n-i].iter().zip(&b2[..n-i]) {num+=p*q;denum+=p*p+q*q}
        if denum<=0.0 {return a}
        let k=2.0*num/denum;
        a[i-1]=k;
        for j in 1..i {a[j-1]=aa[j-1]-k*aa[i-j-1]}
        if i<m {
            aa[..i].copy_from_slice(&a[..i]);
            for j in 0..n-i-1 {
                b1[j]-=k*b2[j];
                b2[j]=b2[j+1]-k*b1[j+1];
            }
        }
    }
    a
}

// dlarfg: reflector de Householder. v[0] recibe beta. Devuelve tau.
fn reflector(v:&mut [f64])->f64{
    let norm=v[1..].iter().map(|x|x*x).sum::<f64>().sqrt();
    if norm==0.0 {return 0.0}
    let beta=-v[0].hypot(norm).copysign(v[0]);
    let tau=(beta-v[0])/beta;
    let scale=1.0/(v[0]-beta);
    for x in &mut v[1..] {*x*=scale}
    v[0]=beta;
    tau
}

// dlahqr sin forma de Schur ni vectores. `h` es de Hessenberg superior, por filas, n x n. None si no converge.
fn hessenberg_eigenvalues(h:&mut [Vec<f64>])->Option<Vec<C>>{
    let n=h.len() as isize;
    let mut w=vec![C::default();n as usize];
    macro_rules! h{($i:expr,$j:expr)=>{h[($i) as usize][($j) as usize]}}
    let ulp=f64::EPSILON;
    let small=f64::MIN_POSITIVE*(n as f64/ulp);
    let mut i=n-1;
    while i>=0 {
        let mut l=0;
        let mut done=false;
        for its in 0..=30*n.max(10) {
            let mut k=i;
            while k>l {
                let sub=h!(k,k-1).abs();
                if sub<=small {break}
                let mut tst=h!(k-1,k-1).abs()+h!(k,k).abs();
                if tst==0.0 {
                    if k>=2 {tst+=h!(k-1,k-2).abs()}
                    if k+1<n {tst+=h!(k+1,k).abs()}
                }
                if sub<=ulp*tst {
                    let sup=h!(k-1,k).abs();
                    let (ab,ba)=(sub.max(sup),sub.min(sup));
                    let (d,e)=(h!(k,k).abs(),(h!(k-1,k-1)-h!(k,k)).abs());
                    let (aa,bb)=(d.max(e),d.min(e));
                    let s=aa+ab;
                    if ba*(ab/s)<=small.max(ulp*(bb*(aa/s))) {break}
                }
                k-=1;
            }
            l=k;
            if l>0 {h!(l,l-1)=0.0}
            if l>=i-1 {done=true;break}
            let (mut h11,mut h21,mut h12,mut h22);
            if its==10 {
                let s=h!(l+1,l).abs()+h!(l+2,l+1).abs();
                h11=0.75*s+h!(l,l);h12=-0.4375*s;h21=s;h22=h11;
            } else if its==20 {
                let s=h!(i,i-1).abs()+h!(i-1,i-2).abs();
                h11=0.75*s+h!(i,i);h12=-0.4375*s;h21=s;h22=h11;
            } else {h11=h!(i-1,i-1);h21=h!(i,i-1);h12=h!(i-1,i);h22=h!(i,i)}
            let s=h11.abs()+h12.abs()+h21.abs()+h22.abs();
            let (mut rt1r,mut rt1i,mut rt2r,mut rt2i)=(0.0,0.0,0.0,0.0);
            if s!=0.0 {
                h11/=s;h21/=s;h12/=s;h22/=s;
                let tr=(h11+h22)/2.0;
                let det=(h11-tr)*(h22-tr)-h12*h21;
                let disc=det.abs().sqrt();
                if det>=0.0 {rt1r=tr*s;rt2r=rt1r;rt1i=disc*s;rt2i=-rt1i}
                else {
                    rt1r=tr+disc;rt2r=tr-disc;
                    rt1r=if (rt1r-h22).abs()<=(rt2r-h22).abs() {rt1r*s} else {rt2r*s};
                    rt2r=rt1r;
                }
            }
            let mut v:[f64;3];
            let mut m=i-2;
            loop {
                let sub=h!(m+1,m);
                let s=(h!(m,m)-rt2r).abs()+rt2i.abs()+sub.abs();
                let h21s=sub/s;
                v=[h21s*h!(m,m+1)+(h!(m,m)-rt1r)*((h!(m,m)-rt2r)/s)-rt1i*(rt2i/s),
                    h21s*(h!(m,m)+h!(m+1,m+1)-rt1r-rt2r),h21s*h!(m+2,m+1)];
                let s=v[0].abs()+v[1].abs()+v[2].abs();
                for x in &mut v {*x/=s}
                if m==l {break}
                if h!(m,m-1).abs()*(v[1].abs()+v[2].abs())<=ulp*v[0].abs()*(h!(m-1,m-1).abs()+h!(m,m).abs()+h!(m+1,m+1).abs()) {break}
                m-=1;
            }
            for k in m..i {
                let nr=3.min(i-k+1) as usize;
                if k>m {for r in 0..nr {v[r]=h!(k+r as isize,k-1)}}
                let t1=reflector(&mut v[..nr]);
                if k>m {
                    h!(k,k-1)=v[0];h!(k+1,k-1)=0.0;
                    if k<i-1 {h!(k+2,k-1)=0.0}
                } else if m>l {h!(k,k-1)*=1.0-t1}
                let u=[1.0,v[1],if nr==3 {v[2]} else {0.0}];
                for j in k..=i {
                    let sum:f64=(0..nr).map(|r|u[r]*h!(k+r as isize,j)).sum();
                    for r in 0..nr {h!(k+r as isize,j)-=sum*t1*u[r]}
                }
                for j in l..=(k+3).min(i) {
                    let sum:f64=(0..nr).map(|r|u[r]*h!(j,k+r as isize)).sum();
                    for r in 0..nr {h!(j,k+r as isize)-=sum*t1*u[r]}
                }
            }
        }
        if !done {return None}
        if l==i {w[i as usize]=C::new(h!(i,i),0.0)}
        else {
            // dlanv2, solo los valores propios del bloque 2x2.
            let (a,b,c,d)=(h!(i-1,i-1),h!(i-1,i),h!(i,i-1),h!(i,i));
            let p=0.5*(a-d);
            let (big,little)=(b.abs().max(c.abs()),b.abs().min(c.abs())*1f64.copysign(b)*1f64.copysign(c));
            let scale=p.abs().max(big);
            let z=if scale==0.0 {0.0} else {p/scale*p+big/scale*little};
            let (x,y)=if z>=0.0 {
                let z=p+(scale.sqrt()*z.sqrt()).copysign(p);
                (C::new(d+z,0.0),C::new(if z==0.0 {d} else {d-big/z*little},0.0))
            } else {
                let im=scale.sqrt()*(-z).sqrt();
                (C::new(d+p,im),C::new(d+p,-im))
            };
            w[i as usize-1]=x;w[i as usize]=y;
        }
        i=l-1;
    }
    Some(w)
}

// Polynomial_evaluateWithDerivative(_z). `c` va de la potencia 0 a la más alta.
fn evaluate(c:&[f64],z:C)->(C,C){
    let (mut p,mut dp)=(C::new(c[c.len()-1],0.0),C::default());
    for &k in c[..c.len()-1].iter().rev() {dp=dp*z+p;p=p*z+k}
    (p,dp)
}
// Polynomial_polish_complexroot_nr y Polynomial_polish_realroot.
fn polish(c:&[f64],mut root:C)->C{
    let mut best=root;
    let mut ymin=1e308;
    for _ in 0..80 {
        let (y,dy)=evaluate(c,root);
        let size=y.norm();
        if size>ymin||(size-ymin).abs()<EPS {return best}
        ymin=size;
        best=root;
        if dy.norm()==0.0 {return root}
        root-=y/dy;
    }
    root
}
/// Polynomial_to_Roots.
pub fn polynomial_to_roots(c:&[f64])->Option<Vec<C>>{
    let n=c.len()-1;
    let mut h=vec![vec![0.0;n];n];
    for i in 0..n {h[i][n-1]=-(c[i]/c[n]);if i>0 {h[i][i-1]=1.0}}
    // Con orden 1 la columna y la subdiagonal no coinciden.
    let mut roots=hessenberg_eigenvalues(&mut h)?;
    let mut i=0;
    while i<n {
        let old=roots[i];
        roots[i]=polish(c,old);
        if old.im!=0.0&&i+1<n&&roots[i+1]==old.conj() {roots[i+1]=roots[i].conj();i+=1}
        i+=1;
    }
    Some(roots)
}

#[derive(Clone,Copy,Debug)]
pub struct FormantPoint{pub frequency:f64,pub bandwidth:f64}
pub struct Formant{pub grid:Grid,pub intensity:Vec<f64>,pub frames:Vec<Vec<FormantPoint>>}

#[derive(Clone,Copy,Debug)]
pub struct Settings{pub time_step:f64,pub formants:f64,pub ceiling:f64,pub half_window:f64,pub pre_emphasis:f64,pub safety_margin:f64}
impl Default for Settings{
    /// Valores iniciales de "To Formant (burg)": 0, 5, 5500, 0.025, 50.
    fn default()->Self{Self{time_step:0.0,formants:5.0,ceiling:5500.0,half_window:0.025,pre_emphasis:50.0,safety_margin:50.0}}
}

fn burg_frame(x:&[f64],poles:usize,nyquist:f64,margin:f64)->Vec<FormantPoint>{
    let a=burg(x,poles);
    let mut c:Vec<f64>=a.iter().rev().map(|v|-v).collect();
    c.push(1.0);
    let Some(roots)=polynomial_to_roots(&c) else {return Vec::new()};
    let mut out:Vec<FormantPoint>=roots.into_iter()
        // Roots_fixIntoUnitCircle
        .map(|z|if z.norm()>1.0 {C::new(1.0,0.0)/z.conj()} else {z})
        .filter(|z|z.im>=0.0)
        .map(|z|FormantPoint{frequency:z.im.atan2(z.re).abs()*nyquist/PI,bandwidth:-z.norm_sqr().ln()*nyquist/PI})
        .filter(|f|f.frequency>=margin&&f.frequency<=nyquist-margin).collect();
    out.sort_by(|p,q|p.frequency.total_cmp(&q.frequency)); // Formant_sort
    out
}

/// Sound_to_Formant_burg.
pub fn sound_to_formant_burg(me:&Sound,s:&Settings)->Result<Formant,String>{
    let ok=|v:f64|v.is_finite()&&v>0.0;
    if !ok(s.formants)||!ok(s.half_window)||!s.time_step.is_finite()||!s.ceiling.is_finite()||!s.pre_emphasis.is_finite()||s.formants>30.0 {
        return Err("Parámetros de formantes inválidos.".into())
    }
    let nyquist=0.5/me.dx;
    let mut sound=if s.ceiling<=0.0||(s.ceiling/nyquist-1.0).abs()<1e-12 {OwnedSound::copy(me)} else {resample(me,s.ceiling*2.0,50)?};
    let poles=(2.0*s.formants+0.5).floor() as usize;
    pre_emphasize(&mut sound,s.pre_emphasis);
    sound.with(|x|{
        let dt=if s.time_step>0.0 {s.time_step} else {s.half_window/4.0};
        let duration=x.nx as f64*x.dx;
        let window_duration=2.0*s.half_window;
        let mut n=1+((duration-window_duration)/dt).floor() as isize;
        let mut size=(window_duration/x.dx).floor() as usize;
        let half=(size/2) as isize;
        if size<poles+1 {return Err("La ventana de formantes es demasiado corta.".to_string())}
        let mut t1=0.5f64.mul_add((-((n-1) as f64)).mul_add(dt,duration-x.dx),x.x1); // fusionado, como el ejecutable
        if n<1 {n=1;t1=x.x1+0.5*duration;size=x.nx}
        let grid=Grid{xmin:x.xmin,xmax:x.xmax,nx:n as usize,dx:dt,x1:t1};
        let m=(size+1) as f64;
        let edge=(-12.0f64).exp();
        let window:Vec<f64>=(1..=size).map(|i|{let d=i as f64-0.5*m;((-48.0*d*d/m/m).exp()-edge)/(1.0-edge)}).collect();
        let g=x.grid();
        let list=parallel(n as usize,||(),|_,i|{
            let left=g.low(grid.x(i as isize+1));
            let start=(left+1-half).max(1);
            let end=(left+half).min(x.nx as isize);
            let mut frame:Vec<f64>=(start..=end).map(|k|x.mono(k)).collect();
            let peak=frame.iter().fold(0.0f64,|a,v|a.max(v*v));
            if peak==0.0 {return (peak,Vec::new())}
            for (v,w) in frame.iter_mut().zip(&window) {*v*=w}
            (peak,burg_frame(&frame,poles,0.5/x.dx,s.safety_margin))
        });
        let (intensity,frames)=list.into_iter().unzip();
        Ok(Formant{grid,intensity,frames})
    })
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn known_roots(){
        // (x-0.5)(x+2)(x^2-1.6x+0.8)
        let mut c=vec![1.0];
        for f in [vec![-0.5,1.0],vec![2.0,1.0],vec![0.8,-1.6,1.0]] {
            let mut out=vec![0.0;c.len()+f.len()-1];
            for (i,a) in c.iter().enumerate() {for (j,b) in f.iter().enumerate() {out[i+j]+=a*b}}
            c=out;
        }
        let r=polynomial_to_roots(&c).unwrap();
        for want in [C::new(0.5,0.0),C::new(-2.0,0.0),C::new(0.8,0.4),C::new(0.8,-0.4)] {
            assert!(r.iter().any(|z|(z-want).norm()<1e-12),"{r:?}");
        }
    }
    #[test]fn resampling_keeps_a_tone(){
        let x:Vec<f64>=(0..16000).map(|i|(2.0*PI*440.0*(i as f64+0.5)/16000.0).sin()).collect();
        let z=[&x[..]];
        let s=Sound::new(&z,16000.0).unwrap();
        for rate in [32000.0,11025.0] {
            let y=resample(&s,rate,50).unwrap();
            for i in y.z[0].len()/4..y.z[0].len()/2 {
                // Al duplicar, Praat alinea los bordes de las muestras y no sus centros: el tono queda a un cuarto de muestra.
                let t=y.x1+i as f64*y.dx+if rate==32000.0 {0.25/16000.0} else {0.0};
                assert!((y.z[0][i]-(2.0*PI*440.0*t).sin()).abs()<1e-3);
            }
        }
    }
    #[test]fn finds_a_resonance(){
        let (f,b,fs)=(1000.0f64,80.0f64,10000.0f64);
        let r=(-PI*b/fs).exp();
        let mut x=vec![0.0;5000];
        for i in 0..x.len() {
            let e=if i%100==0 {1.0} else {0.0};
            x[i]=e+2.0*r*(2.0*PI*f/fs).cos()*if i>0 {x[i-1]} else {0.0}-r*r*if i>1 {x[i-2]} else {0.0};
        }
        let z=[&x[..]];
        let s=Sound::new(&z,fs).unwrap();
        let out=sound_to_formant_burg(&s,&Settings{ceiling:5000.0,..Settings::default()}).unwrap();
        assert!(out.frames[20].iter().any(|p|(p.frequency-f).abs()<15.0));
    }
}
