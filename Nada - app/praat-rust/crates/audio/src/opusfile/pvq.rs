/* Copyright (c) 2007-2008 CSIRO
   Copyright (c) 2007-2009 Xiph.Org Foundation
   Copyright (c) 2007-2009 Timothy B. Terriberry
   Written by Timothy B. Terriberry and Jean-Marc Valin */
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
// external/opusfile/opus/celt/cwrs.c
/* Copyright (c) 2007-2008 CSIRO
   Copyright (c) 2007-2009 Xiph.Org Foundation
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
// external/opusfile/opus/celt/vq.c

use super::entdec::Decoder;

fn rotation1(x:&mut [f32],step:usize,c:f32,s:f32){
    let n=x.len();
    for j in (0..n-step).chain((0..n.saturating_sub(2*step)).rev()){
        let (a,b)=(x[j],x[j+step]);
        x[j+step]=c.mul_add(b,s*a);
        x[j]=c.mul_add(a,-(s*b));
    }
}
fn rotation(x:&mut [f32],k:usize,spread:usize,stride:usize){
    let n=x.len();
    if 2*k>=n||spread==0{return}
    let g=n as f32/(n+[0,15,10,5][spread]*k) as f32;
    let theta=0.5*g*g;
    let cos=|v:f32|((std::f32::consts::FRAC_PI_2*v) as f64).cos() as f32;
    let (c,s)=(cos(theta),cos(1.-theta));
    let mut step=0;
    if n>=8*stride {
        step=1;
        while (step*step+step)*stride+stride/4<n {step+=1;}
    }
    for part in x.chunks_exact_mut(n/stride) {
        if step>0 {rotation1(part,step,s,c);}
        rotation1(part,1,c,s);
    }
}

pub fn unquant(d:&mut Decoder,x:&mut [f32],mut k:usize,spread:usize,level:f32,stride:usize)->u32{
    let n=x.len();
    let pulses=k;
    // Recurrencia de CELT_PVQ_U, incluida la columna k+1 de V(n,k).
    let mut u=vec![vec![0u32;k+2];n+1];
    u[0][0]=1;
    for i in 1..=n {
        for j in 1..=k+1 {
            u[i][j]=u[i-1][j]+u[i][j-1]+u[i-1][j-1];
        }
    }
    let mut index=d.uint(u[n][k]+u[n][k+1]);
    let mut yy=0.;
    for i in 0..n {
        let row=&u[n-i];
        let neg=index>=row[k+1];
        if neg {index-=row[k+1];}
        let before=k;
        if i==n-1 {k=0;}
        else{
            while row[k]>index {k-=1;}
            index-=row[k];
        }
        let v=(before-k) as f32;
        x[i]=if neg {-v}else{v};
        yy+=v*v;
    }
    let gain=(1./yy.sqrt())*level;
    for v in x.iter_mut(){*v*=gain;}
    let mut mask=0;
    for (i,part) in x.chunks_exact(n/stride).enumerate(){
        if part.iter().any(|&v|v!=0.) {mask|=1<<i;}
    }
    rotation(x,pulses,spread,stride);
    mask
}
