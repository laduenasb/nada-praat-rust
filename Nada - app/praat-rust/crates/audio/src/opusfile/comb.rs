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
// external/opusfile/opus/celt/celt.c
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

use super::{decoder::WINDOW,entdec::Decoder};
#[derive(Default,Clone,Copy,PartialEq)]
pub struct Params {
    period:usize,gain:f32,tap:usize
}
impl Params {
    pub fn decode(d:&mut Decoder,bits:u32)->Self {
        if d.tell()+16>bits||!d.bit_logp(1){return Self::default()}
        let octave=d.uint(6);
        let period=((16<<octave)+d.bits(4+octave)-1) as usize;
        let gain=0.09375*(d.bits(3)+1) as f32;
        let tap=if d.tell()+2<=bits {d.icdf(&[2,1,0],2)}else{0};
        Self{period,gain,tap}
    }
    fn add(self,x:&[f32],pos:usize,w:f32,mut y:f32)->f32 {
        let g=[[0.306640625,0.2170410156,0.1296386719],
               [0.4638671875,0.2680664062,0.],
               [0.7998046875,0.1000976562,0.]][self.tap];
        let p=pos-self.period.max(15);
        for j in 0..3 {
            let t=if j==0 {x[p]}else{x[p+j]+x[p-j]};
            y=(w*(self.gain*g[j])).mul_add(t,y);
        }
        y
    }
}
#[derive(Default)]
pub struct Filter {
    pub(super) history:Vec<f32>,old:Params,current:Params,
}
impl Filter {
    pub fn apply(&mut self,x:&mut [f32],next:Params){
        let h=&mut self.history;
        h.resize(2048,0.);
        for (i,v) in x.iter_mut().enumerate(){
            let (a,b)=if i<120 {(self.old,self.current)}else{(self.current,next)};
            if a!=b&&i<240 {
                let w=WINDOW[i%120].powi(2);
                *v=a.add(h,h.len(),1.-w,*v);
                *v=b.add(h,h.len(),w,*v);
            }else if b.gain!=0. {
                *v=b.add(h,h.len(),1.,*v);
            }
            h.push(*v);
        }
        h.drain(..x.len());
        self.old=if x.len()==120 {self.current}else{next};
        self.current=next;
    }
}

impl Filter {
    pub fn conceal(&mut self,x:&[f32],overlap:&mut Vec<f32>){
        let n=x.len()-120;
        self.history.extend_from_slice(x);
        let mut tmp=[0.;120];
        for i in 0..120 {
            tmp[i]=self.current.add(&self.history,2048+n+i,-1.,x[n+i]);
        }
        self.history.truncate(2048+n);
        self.history.drain(..n);
        overlap.resize(60,0.);
        for i in 0..60 {overlap[i]=WINDOW[i].mul_add(tmp[119-i],WINDOW[119-i]*tmp[i]);}
    }
}
