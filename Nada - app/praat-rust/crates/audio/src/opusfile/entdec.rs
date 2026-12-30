/* Copyright (c) 2001-2011 Timothy B. Terriberry
   Copyright (c) 2008-2009 Xiph.Org Foundation */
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
// external/opusfile/opus/celt/entdec.c
/* Copyright (c) 2001-2011 Timothy B. Terriberry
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
// external/opusfile/opus/celt/entcode.c

pub struct Decoder<'a> {
    data:&'a [u8],
    offs:usize,
    end_offs:usize,
    window:u32,
    available:u32,
    pub total:u32,
    pub rng:u32,
    val:u32,
    ext:u32,
    rem:u32,
    pub error:bool,
}

impl<'a> Decoder<'a> {
    pub fn new(data:&'a [u8])->Self{
        let mut d=Self{data,offs:0,end_offs:0,window:0,available:0,total:9,rng:128,val:0,ext:0,rem:0,error:false};
        d.rem=d.byte();
        d.val=127-(d.rem>>1);
        d.normalize();
        d
    }

    pub fn shrink(&mut self,len:usize){self.data=&self.data[..len];}
    fn byte(&mut self)->u32 {
        if self.offs>=self.data.len(){return 0}
        self.offs+=1;
        self.data[self.offs-1] as u32
    }

    fn normalize(&mut self){
        while self.rng<=1<<23 {
            self.total+=8;
            self.rng<<=8;
            let sym=self.rem;
            self.rem=self.byte();
            let v=(sym<<8|self.rem)>>1;
            self.val=((self.val<<8)+(255&!v))&0x7fff_ffff;
        }
    }

    pub fn tell(&self)->u32 {self.total-(32-self.rng.leading_zeros())}
    pub fn tell_frac(&self)->u32 {
        const CORRECTION:[u32;8]=[35733,38967,42495,46340,50535,55109,60097,65535];
        let l=32-self.rng.leading_zeros();
        let r=self.rng>>(l-16);
        let b=(r>>12)-8;
        (self.total-l)*8-b-u32::from(r>CORRECTION[b as usize])
    }
    pub fn decode(&mut self,ft:u32)->u32 {
        self.ext=self.rng/ft;
        ft-(self.val/self.ext+1).min(ft)
    }
    pub fn decode_bin(&mut self,bits:u32)->u32 {self.decode(1<<bits)}
    pub fn update(&mut self,lo:u32,hi:u32,ft:u32) {
        let s=self.ext*(ft-hi);
        self.val-=s;
        self.rng=if lo>0 {self.ext*(hi-lo)}else{self.rng-s};
        self.normalize();
    }
    pub fn bit_logp(&mut self,logp:u32)->bool{
        let s=self.rng>>logp;
        let ret=self.val<s;
        if ret {self.rng=s;}else{self.val-=s;self.rng-=s;}
        self.normalize();
        ret
    }
    pub fn icdf(&mut self,cdf:&[u8],ftb:u32)->usize{
        let r=self.rng>>ftb;
        let mut s=self.rng;
        for (i,&x) in cdf.iter().enumerate(){
            let t=s;
            s=r*x as u32;
            if self.val>=s {
                self.val-=s;
                self.rng=t-s;
                self.normalize();
                return i
            }
        }
        self.error=true;
        0
    }
    pub fn uint(&mut self,ft:u32)->u32{
        let bits=(32-(ft-1).leading_zeros()).saturating_sub(8);
        let n=((ft-1)>>bits)+1;
        let s=self.decode(n);
        self.update(s,s+1,n);
        let v=(s<<bits)|self.bits(bits);
        if v<ft {v}else{self.error=true;ft-1}
    }
    pub fn bits(&mut self,n:u32)->u32 {
        if self.available<n {
            while self.available<=24 {
                if self.end_offs<self.data.len(){
                    self.end_offs+=1;
                    self.window|=(self.data[self.data.len()-self.end_offs] as u32)<<self.available;
                }
                self.available+=8;
            }
        }
        let v=self.window&((1<<n)-1);
        self.window>>=n;
        self.available-=n;
        self.total+=n;
        v
    }
}
