/* Copyright (c) 2007-2008 CSIRO
   Copyright (c) 2007-2010 Xiph.Org Foundation
   Copyright (c) 2008 Gregory Maxwell
   Written by Jean-Marc Valin and Gregory Maxwell */
/*
   Redistribution and use in source and binary forms, with or without
   modification, are permitted provided that the following conditions
   are met:

   - Redistributions of source code must retain the above copyright
   notice, this list of conditions and the following disclaimer.

   - Redistributions in binary form must reproduce the above copyright
   notice, this list of conditions and the following disclaimer in the
   documentation and/or other materials provided with the distribution.

   THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
   ``AS IS'' AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
   LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
   A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT OWNER
   OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL,
   EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO,
   PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR
   PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF
   LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING
   NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS
   SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
*/
// external/opusfile/opus/celt/celt_decoder.c
/* Copyright (c) 2009-2010 Xiph.Org Foundation
   Written by Jean-Marc Valin */
/*
   Redistribution and use in source and binary forms, with or without
   modification, are permitted provided that the following conditions
   are met:

   - Redistributions of source code must retain the above copyright
   notice, this list of conditions and the following disclaimer.

   - Redistributions in binary form must reproduce the above copyright
   notice, this list of conditions and the following disclaimer in the
   documentation and/or other materials provided with the distribution.

   THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
   ``AS IS'' AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
   LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
   A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT OWNER
   OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL,
   EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO,
   PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR
   PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF
   LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING
   NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS
   SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
*/
// external/opusfile/opus/celt/celt_lpc.c
/* Copyright (c) 2007-2008 CSIRO
   Copyright (c) 2007-2009 Xiph.Org Foundation
   Written by Jean-Marc Valin */
/**
   @file pitch.c
   @brief Pitch analysis
 */

/*
   Redistribution and use in source and binary forms, with or without
   modification, are permitted provided that the following conditions
   are met:

   - Redistributions of source code must retain the above copyright
   notice, this list of conditions and the following disclaimer.

   - Redistributions in binary form must reproduce the above copyright
   notice, this list of conditions and the following disclaimer in the
   documentation and/or other materials provided with the distribution.

   THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
   ``AS IS'' AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
   LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
   A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT OWNER
   OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL,
   EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO,
   PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR
   PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF
   LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING
   NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS
   SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
*/
// external/opusfile/opus/celt/pitch.c

use super::{comb::Filter,decoder::WINDOW};

fn dot(x:&[f32],y:&[f32])->f32{
    x.iter().zip(y).fold(0.,|s,(&a,&b)|a.mul_add(b,s))
}
fn lpc<const P:usize>(x:&[f32])->[f32;P] {
    let fast=x.len()-P;
    let mut ac=[0f32;25];
    for i in 0..=P {
        ac[i]=dot(&x[..fast],&x[i..])+dot(&x[fast..],&x[fast+i..]);
        if i>0 {
            let k=i as f32;
            ac[i]=if P==4 {(-ac[i]*(0.008*k)).mul_add(0.008*k,ac[i])}else{(-ac[i]*(0.008*0.008)*k).mul_add(k,ac[i])};
        }
    }
    ac[0]*=1.0001;
    let mut error=ac[0];
    let mut a=[0f32;P];
    if error!=0. {
        for i in 0..P {
            let mut rr=0.;
            for j in 0..i {rr=a[j].mul_add(ac[i-j],rr);}
            let r= -(rr+ac[i+1])/error;
            a[i]=r;
            for j in 0..(i+1)/2 {
                let (u,v)=(a[j],a[i-1-j]);
                a[j]=r.mul_add(v,u);
                a[i-1-j]=r.mul_add(u,v);
            }
            error=(-r*r).mul_add(error,error);
            if error<0.001*ac[0] {break}
        }
    }
    a
}

fn best(corr:&[f32],y:&[f32],len:usize)->[usize;2] {
    let mut power=y[..len].iter().fold(1.,|s,&v|v.mul_add(v,s));
    let mut top=[(-1.,0.,0),(-1.,0.,1)];
    for (i,&v) in corr.iter().enumerate(){
        if v>0. {
            let num=(v*1e-12).powi(2);
            if num*top[1].1>top[1].0*power {
                top[1]=(num,power,i);
                if num*top[0].1>top[0].0*power {top.swap(0,1);}
            }
        }
        power=(power+y[i+len].mul_add(y[i+len],-y[i]*y[i])).max(1.);
    }
    [top[0].2,top[1].2]
}

fn pitch(filters:&[Filter])->usize{
    let mut y=[0.;1024];
    for f in filters {
        let x=&f.history;
        y[0]+=0.5*(0.5*x[1]+x[0]);
        for i in 1..1024 {y[i]+=0.5*(0.5*(x[2*i-1]+x[2*i+1])+x[2*i]);}
    }
    let mut a=lpc::<4>(&y);
    let mut scale=1.;
    for v in &mut a {scale*=0.9;*v*=scale;}
    let coef=[a[0]+0.8,0.8f32.mul_add(a[0],a[1]),0.8f32.mul_add(a[1],a[2]),0.8f32.mul_add(a[2],a[3]),0.8*a[3]];
    for i in (0..1024).rev(){
        for j in 0..i.min(5) {y[i]=coef[j].mul_add(y[i-j-1],y[i]);}
    }
    let q:Vec<_>=y.iter().step_by(2).copied().collect();
    let coarse:Vec<_>=(0..155).map(|j|dot(&q[180..],&q[j..])).collect();
    let peaks=best(&coarse,&q,332);
    let mut fine=[0.;310];
    for i in 0usize..310 {
        if peaks.iter().any(|&j|i.abs_diff(2*j)<=2){
            fine[i]=dot(&y[360..],&y[i..]).max(-1.);
        }
    }
    let j=best(&fine,&y,664)[0];
    let mut lag=720-2*j;
    if j>0&&j<309 {
        let (a,b,c)=(fine[j-1],fine[j],fine[j+1]);
        if c-a>0.7*(b-a){lag+=1;}else if a-c>0.7*(b-c){lag-=1;}
    }
    lag
}

#[derive(Default)]
pub struct Plc {
    pub losses:usize,
    pub skip:bool,
    lag:usize,
    coef:[[f32;24];2],
}
impl Plc {
    pub fn conceal(&mut self,filters:&mut [Filter],overlap:&mut [Vec<f32>],n:usize){
        if self.losses==0 {self.lag=pitch(filters);}
        let lag=self.lag;
        let len=(2*lag).min(1024);
        for (c,f) in filters.iter_mut().enumerate(){
            let h=&f.history;
            if self.losses==0 {
                let mut windowed=h[1024..].to_vec();
                for j in 0..120 {
                    windowed[j]*=WINDOW[j];
                    windowed[1023-j]*=WINDOW[j];
                }
                self.coef[c]=lpc(&windowed);
            }
            let a=&self.coef[c];
            let mut exc=Vec::with_capacity(len);
            for i in 2048-len..2048 {
                let mut sum=h[i];
                for j in (0..24).rev(){sum=a[j].mul_add(h[i-j-1],sum);}
                exc.push(sum);
            }
            let power=|x:&[f32]|x.iter().fold(1f32,|s,&v|v.mul_add(v,s));
            let e1=power(&exc[len/2..]);
            let e2=power(&exc[..len/2]);
            let decay=(e1.min(e2)/e2).sqrt();
            let mut attenuation=if self.losses==0 {decay}else{0.8*decay};
            let mut signal=h[2024..].to_vec();
            let mut s1=0.;
            for i in 0..n+120 {
                let j=i%lag;
                if j==0&&i>0 {attenuation*=decay;}
                let v=h[2048-lag+j];
                s1=v.mul_add(v,s1);
                let mut sum=attenuation*exc[len-lag+j];
                for k in (i%4..24).rev().chain(0..i%4){
                    sum=(-a[k]).mul_add(signal[i+23-k],sum);
                }
                signal.push(sum);
            }
            let x=&mut signal[24..];
            let s2=dot(x,x);
            if !(s1>0.2*s2){x.fill(0.);}
            else if s1<s2 {
                let ratio=((s1+1.)/(s2+1.)).sqrt();
                for (i,v) in x.iter_mut().enumerate(){
                    *v*=if i<120 {(-WINDOW[i]).mul_add(1.-ratio,1.)}else{ratio};
                }
            }
            f.conceal(x,&mut overlap[c]);
        }
        self.losses+=1;
    }
}
