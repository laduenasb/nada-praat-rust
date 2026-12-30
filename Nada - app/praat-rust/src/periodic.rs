// SPDX-License-Identifier: GPL-3.0-or-later
// Direct Rust translation, 2026-12-26, from Praat 7.0.04, praat/praat 8909a1f7e79738ce815e0171ad3685bdfc9f5ef7.
// fon/Pitch_to_PointProcess.cpp, Paul Boersma: findExtremum_3, Sound_findExtremum, Sound_findMaximumCorrelation,
//   Sound_Pitch_to_PointProcess_cc y _peaks.
// fon/Sound_to_PointProcess.cpp, Paul Boersma: _periodic_cc y _periodic_peaks.
// fon/AmplitudeTier.cpp, Paul Boersma: Sound_getHannWindowedRms, PointProcess_Sound_to_AmplitudeTier_period.
// fon/PointProcess.cpp, Paul Boersma: PointProcess_addPoint. See COPYING.
use super::{Sound,PI,pitch::{self,Pitch,Settings},point_process::PointProcess,shimmer::AmplitudeTier};

// PointProcess_addPoint: conserva el orden y descarta un tiempo ya presente.
fn add_point(t:&mut Vec<f64>,x:f64){
    if t.last().map_or(true,|&last|x>=last) {t.push(x);return}
    let left=t.partition_point(|&v|v<=x);
    if left==0||t[left-1]!=x {t.insert(left,x)}
}

// findExtremum_3 sobre n valores. Devuelve una posición real desde 1, o 0 si no hay valores.
fn find_extremum_3(v:&[f64],maxima:bool,minima:bool)->f64{
    let n=v.len();
    let all=maxima==minima;
    let score=|x:f64|if all {x.abs()} else if maxima {x} else {-x};
    match n{
        0=>return 0.0,
        1=>return 1.0,
        2=>{let (a,b)=(score(v[0]),score(v[1]));return if a>b {1.0} else if a<b {2.0} else {1.5}}
        _=>{}
    }
    let (mut imin,mut imax)=(0,0);
    for i in 1..n {
        if v[i]<v[imin] {imin=i}
        if v[i]>v[imax] {imax=i}
    }
    if v[imin]==v[imax] {return 0.5*(n as f64+1.0)}
    let i=if all {if v[imin].abs()>v[imax].abs() {imin} else {imax}} else if maxima {imax} else {imin};
    if i==0 {return 1.0}
    if i==n-1 {return n as f64}
    (i+1) as f64+0.5*(v[i+1]-v[i-1])/(2.0*v[i]-v[i-1]-v[i+1])
}

fn find_extremum(me:&Sound,tmin:f64,tmax:f64,maxima:bool,minima:bool)->f64{
    let g=me.grid();
    let imin=g.low(tmin).max(1);
    let imax=g.high(tmax).min(me.nx as isize);
    // Con más de un canal Praat solo mira los dos primeros.
    let values:Vec<f64>=(imin..=imax).map(|i|{let k=i as usize-1;if me.z.len()>1 {0.5*(me.z[0][k]+me.z[1][k])} else {me.z[0][k]}}).collect();
    let i=find_extremum_3(&values,maxima,minima);
    if i!=0.0 {me.x1+((imin-1) as f64+i-1.0)*me.dx} else {0.5*(tmin+tmax)}
}

/// Sound_findMaximumCorrelation. Devuelve (correlación, instante, pico). Sin máximo, el instante no cambia.
fn find_maximum_correlation(me:&Sound,t1:f64,window:f64,tmin2:f64,tmax2:f64)->(f64,f64,f64){
    let g=me.grid();
    let nx=me.nx as isize;
    let half=0.5*window;
    let (ileft1,iright1)=(g.nearest(t1-half),g.nearest(t1+half));
    let (from,to)=(g.low(tmin2-half),g.high(tmax2-half));
    let mut maximum=-1.0;
    let (mut r1_best,mut r3_best,mut ir)=(f64::NAN,f64::NAN,f64::NAN);
    let (mut r1,mut r2,mut r3);
    (r2,r3)=(0.0,0.0);
    let (mut peak,mut tout)=(0.0,t1);
    let mut last=0.0;
    for ileft2 in from..=to {
        let shift=ileft2-ileft1;
        let a=ileft1.max(1).max(1-shift);
        let b=iright1.min(nx).min(nx-shift);
        let (mut norm1,mut norm2,mut product,mut local_peak)=(0.0,0.0,0.0,0.0f64);
        if a<=b {
            for z in me.z {
                let x=&z[a as usize-1..b as usize];
                let y=&z[(a+shift) as usize-1..(b+shift) as usize];
                for (&p,&q) in x.iter().zip(y) {
                    norm1+=p*p;norm2+=q*q;product+=p*q;
                    if q.abs()>local_peak {local_peak=q.abs()}
                }
            }
        }
        r1=r2;r2=r3;
        r3=if norm1==0.0||norm2==0.0 {0.0} else {product/(norm1*norm2 as f64).sqrt()};
        last=r3;
        if r2>maximum&&r2>=r1&&r2>=r3 {
            r1_best=r1;maximum=r2;r3_best=r3;
            ir=(ileft2-1) as f64;
            peak=local_peak;
        }
    }
    if maximum>-1.0 {
        let mut height=f64::NAN;
        let d2r=(maximum-r1_best)+(maximum-r3_best);
        if d2r!=0.0 {
            let dr=0.5*(r3_best-r1_best);
            height=maximum+0.5*dr*dr/d2r;
            ir+=dr/d2r;
        }
        let time=t1+(ir-ileft1 as f64)*me.dx;
        if time>=tmin2&&time<=tmax2 {
            tout=time;
            if height.is_finite() {maximum=height}
        } else {
            let distance=((tmin2-t1)*(tmax2-t1)).sqrt();
            tout=if tmin2<t1 {t1-distance} else {t1+distance};
            if last>maximum {maximum=last}
        }
    }
    (maximum,tout,peak)
}

/// Sound_Pitch_to_PointProcess_cc.
pub fn sound_pitch_to_point_process_cc(sound:&Sound,pitch:&Pitch)->Result<PointProcess,String>{
    let mut point=Vec::new();
    let mut t=pitch.grid.xmin;
    let mut added_right=-1e308;
    let global_peak=sound.z.iter().flat_map(|z|z.iter()).fold(0.0f64,|m,v|m.max(v.abs()));
    while let Some((tleft,tright))=pitch.voiced_interval_after(t) {
        let tmiddle=0.5*(tleft+tright);
        let f0=pitch.value_at_time(tmiddle);
        if f0.is_nan() {return Err("Altura indefinida en mitad de un tramo con voz.".into())}
        let first=find_extremum(sound,tmiddle-0.5/f0,tmiddle+0.5/f0,true,true);
        add_point(&mut point,first);
        let mut tmax=first;
        loop {
            let f0=pitch.value_at_time(tmax);
            if f0.is_nan() {break}
            let (correlation,time,peak)=find_maximum_correlation(sound,tmax,1.0/f0,tmax-1.25/f0,tmax-0.8/f0);
            tmax=time;
            if correlation==-1.0 {tmax-=1.0/f0}
            if tmax<tleft {
                if correlation>0.7&&peak>0.023333*global_peak&&tmax-added_right>0.8/f0 {add_point(&mut point,tmax)}
                break
            }
            if correlation>0.3&&(peak==0.0||peak>0.01*global_peak)&&tmax-added_right>0.8/f0 {add_point(&mut point,tmax)}
        }
        tmax=first;
        loop {
            let f0=pitch.value_at_time(tmax);
            if f0.is_nan() {break}
            let (correlation,time,peak)=find_maximum_correlation(sound,tmax,1.0/f0,tmax+0.8/f0,tmax+1.25/f0);
            tmax=time;
            if correlation==-1.0 {tmax+=1.0/f0}
            if tmax>tright {
                if correlation>0.7&&peak>0.023333*global_peak {add_point(&mut point,tmax);added_right=tmax}
                break
            }
            if correlation>0.3&&(peak==0.0||peak>0.01*global_peak) {add_point(&mut point,tmax);added_right=tmax}
        }
        t=tright;
    }
    PointProcess::new(sound.xmin,sound.xmax,point)
}

/// Sound_Pitch_to_PointProcess_peaks.
pub fn sound_pitch_to_point_process_peaks(sound:&Sound,pitch:&Pitch,maxima:bool,minima:bool)->Result<PointProcess,String>{
    let mut point=Vec::new();
    let mut t=pitch.grid.xmin;
    let mut added_right=-1e308;
    while let Some((tleft,tright))=pitch.voiced_interval_after(t) {
        let tmiddle=0.5*(tleft+tright);
        let f0=pitch.value_at_time(tmiddle);
        if f0.is_nan() {return Err("Altura indefinida en mitad de un tramo con voz.".into())}
        let first=find_extremum(sound,tmiddle-0.5/f0,tmiddle+0.5/f0,maxima,minima);
        add_point(&mut point,first);
        let mut tmax=first;
        loop {
            let f0=pitch.value_at_time(tmax);
            if f0.is_nan() {break}
            tmax=find_extremum(sound,tmax-1.25/f0,tmax-0.8/f0,maxima,minima);
            if tmax-added_right>0.8/f0 {add_point(&mut point,tmax)}
            if tmax<tleft {break}
        }
        tmax=first;
        loop {
            let f0=pitch.value_at_time(tmax);
            if f0.is_nan() {break}
            tmax=find_extremum(sound,tmax+0.8/f0,tmax+1.25/f0,maxima,minima);
            add_point(&mut point,tmax);
            added_right=tmax;
            if tmax>tright {break}
        }
        t=tright;
    }
    PointProcess::new(sound.xmin,sound.xmax,point)
}

/// Sound_to_PointProcess_periodic_cc: altura con autocorrelación y pulsos por correlación cruzada.
pub fn sound_to_point_process_periodic_cc(me:&Sound,fmin:f64,fmax:f64)->Result<PointProcess,String>{
    let p=pitch::raw_ac(me,Settings{floor:fmin,ceiling:fmax,..Settings::raw()})?;
    sound_pitch_to_point_process_cc(me,&p)
}
/// Sound_to_PointProcess_periodic_peaks.
pub fn sound_to_point_process_periodic_peaks(me:&Sound,fmin:f64,fmax:f64,maxima:bool,minima:bool)->Result<PointProcess,String>{
    let p=pitch::raw_ac(me,Settings{floor:fmin,ceiling:fmax,..Settings::raw()})?;
    sound_pitch_to_point_process_peaks(me,&p,maxima,minima)
}

fn hann_windowed_rms(me:&Sound,tmid:f64,left:f64,right:f64)->Option<f64>{
    let (a,b)=me.grid().window(tmid-left,tmid+right)?;
    if b-a+1<3 {return None}
    let (mut squares,mut window_squares)=(0.0,0.0);
    for i in a..=b {
        let t=((i-1) as f64).mul_add(me.dx,me.x1);
        let width=if t<tmid {left} else {right};
        let window=0.5+0.5*(PI*(t-tmid)/width).cos();
        let k=i as usize-1;
        let v=if me.z.len()==1 {me.z[0][k]} else {0.5*(me.z[0][k]+me.z[1][k])}*window;
        squares+=v*v;
        window_squares+=window*window;
    }
    Some((squares/window_squares).sqrt())
}

/// PointProcess_Sound_to_AmplitudeTier_period, en todo el dominio. Err con menos de tres pulsos.
pub fn point_process_sound_to_amplitude_tier(me:&PointProcess,you:&Sound,pmin:f64,pmax:f64,factor:f64)->Result<AmplitudeTier,String>{
    // PointProcess_getWindowPoints: los pulsos fuera del dominio no cuentan.
    let t:Vec<f64>=me.times().iter().copied().filter(|t|*t>=me.xmin&&*t<=me.xmax).collect();
    if t.len()<3 {return Err("Hay menos de tres pulsos.".into())}
    let points=t.windows(3).filter_map(|w|{
        let (p1,p2)=(w[1]-w[0],w[2]-w[1]);
        let ratio=if p1>p2 {p1/p2} else {p2/p1};
        let inside=|p:f64|p>=pmin&&p<=pmax;
        if !(pmin==pmax||inside(p1)&&inside(p2)&&ratio<=factor) {return None}
        hann_windowed_rms(you,w[1],0.2*p1,0.2*p2).filter(|v|v.is_finite()&&*v>0.0).map(|v|(w[1],v))
    }).collect();
    AmplitudeTier::new(me.xmin,me.xmax,points)
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn one_pulse_per_period(){
        let x:Vec<f64>=(0..16000).map(|i|{let p=2.0*PI*200.0*(i as f64+0.5)/16000.0;0.4*p.sin()+0.2*(2.0*p).cos()}).collect();
        let z=[&x[..]];
        let s=Sound::new(&z,16000.0).unwrap();
        for p in [sound_to_point_process_periodic_cc(&s,75.0,600.0),sound_to_point_process_periodic_peaks(&s,75.0,600.0,true,false)] {
            let p=p.unwrap();
            assert!((193..=200).contains(&p.times().len()),"{}",p.times().len());
            assert!(p.times().windows(2).all(|w|(w[1]-w[0]-0.005).abs()<2e-5));
            let a=point_process_sound_to_amplitude_tier(&p,&s,0.0001,0.02,1.3).unwrap();
            assert!(a.points().len()>=p.times().len()-2);
        }
    }
    #[test]fn extremum_rules(){
        assert_eq!(find_extremum_3(&[],true,true),0.0);
        assert_eq!(find_extremum_3(&[1.0,1.0],true,false),1.5);
        assert_eq!(find_extremum_3(&[2.0,2.0,2.0],true,true),2.0);
        assert_eq!(find_extremum_3(&[0.0,1.0,0.0,-3.0,0.0],true,true),4.0);
        assert_eq!(find_extremum_3(&[0.0,1.0,0.0,-3.0,0.0],true,false),2.0);
    }
}
