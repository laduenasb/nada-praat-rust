/***********************************************************************
Copyright (c) 2006-2011, Skype Limited. All rights reserved.
Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions
are met:
- Redistributions of source code must retain the above copyright notice,
this list of conditions and the following disclaimer.
- Redistributions in binary form must reproduce the above copyright
notice, this list of conditions and the following disclaimer in the
documentation and/or other materials provided with the distribution.
- Neither the name of Internet Society, IETF or IETF Trust, nor the
names of specific contributors, may be used to endorse or promote
products derived from this software without specific prior written
permission.
THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE
ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT OWNER OR CONTRIBUTORS BE
LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR
CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF
SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS
INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN
CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE)
ARISING IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE
POSSIBILITY OF SUCH DAMAGE.
***********************************************************************/
// external/opusfile/opus/silk/PLC.c
/***********************************************************************
Copyright (c) 2006-2011, Skype Limited. All rights reserved.
Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions
are met:
- Redistributions of source code must retain the above copyright notice,
this list of conditions and the following disclaimer.
- Redistributions in binary form must reproduce the above copyright
notice, this list of conditions and the following disclaimer in the
documentation and/or other materials provided with the distribution.
- Neither the name of Internet Society, IETF or IETF Trust, nor the
names of specific contributors, may be used to endorse or promote
products derived from this software without specific prior written
permission.
THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE
ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT OWNER OR CONTRIBUTORS BE
LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR
CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF
SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS
INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN
CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE)
ARISING IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE
POSSIBILITY OF SUCH DAMAGE.
***********************************************************************/
// external/opusfile/opus/silk/CNG.c
/***********************************************************************
Copyright (c) 2006-2011, Skype Limited. All rights reserved.
Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions
are met:
- Redistributions of source code must retain the above copyright notice,
this list of conditions and the following disclaimer.
- Redistributions in binary form must reproduce the above copyright
notice, this list of conditions and the following disclaimer in the
documentation and/or other materials provided with the distribution.
- Neither the name of Internet Society, IETF or IETF Trust, nor the
names of specific contributors, may be used to endorse or promote
products derived from this software without specific prior written
permission.
THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE
ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT OWNER OR CONTRIBUTORS BE
LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR
CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF
SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS
INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN
CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE)
ARISING IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE
POSSIBILITY OF SUCH DAMAGE.
***********************************************************************/
// external/opusfile/opus/silk/sum_sqr_shift.c
/***********************************************************************
Copyright (c) 2006-2011, Skype Limited. All rights reserved.
Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions
are met:
- Redistributions of source code must retain the above copyright notice,
this list of conditions and the following disclaimer.
- Redistributions in binary form must reproduce the above copyright
notice, this list of conditions and the following disclaimer in the
documentation and/or other materials provided with the distribution.
- Neither the name of Internet Society, IETF or IETF Trust, nor the
names of specific contributors, may be used to endorse or promote
products derived from this software without specific prior written
permission.
THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE
ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT OWNER OR CONTRIBUTORS BE
LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR
CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF
SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS
INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN
CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE)
ARISING IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE
POSSIBILITY OF SUCH DAMAGE.
***********************************************************************/
// external/opusfile/opus/silk/bwexpander.c
/***********************************************************************
Copyright (c) 2006-2011, Skype Limited. All rights reserved.
Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions
are met:
- Redistributions of source code must retain the above copyright notice,
this list of conditions and the following disclaimer.
- Redistributions in binary form must reproduce the above copyright
notice, this list of conditions and the following disclaimer in the
documentation and/or other materials provided with the distribution.
- Neither the name of Internet Society, IETF or IETF Trust, nor the
names of specific contributors, may be used to endorse or promote
products derived from this software without specific prior written
permission.
THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE
ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT OWNER OR CONTRIBUTORS BE
LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR
CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF
SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS
INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN
CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE)
ARISING IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE
POSSIBILITY OF SUCH DAMAGE.
***********************************************************************/
// external/opusfile/opus/silk/Inlines.h

use super::{State,nlsf,mul};

fn power(x:&[i32])->(i32,u32){
    let sum=|shift:u32|x.chunks(2).map(|pair|pair.iter().map(|&v|(v*v) as u32).sum::<u32>()>>shift).sum::<u32>();
    let n=x.len() as u32;
    let shift=31-n.leading_zeros();
    let shift=(shift+3).saturating_sub((n+sum(shift)).leading_zeros());
    (sum(shift) as i32,shift)
}

fn sqrt_approx(x:i32)->i32{
    if x<=0 {return 0}
    let lz=x.leading_zeros();
    let frac=x.rotate_right(24u32.wrapping_sub(lz))&127;
    let y=if lz&1!=0 {32768}else{46214}>>(lz/2);
    y+mul(y,213*frac)
}

pub(super) fn expand(a:&mut [i32],mut chirp:i32){
    let delta=chirp-65536;
    for x in a {
        *x=(*x*chirp+32768)>>16;
        chirp+=(chirp*delta+32768)>>16;
    }
}

fn random(seed:&mut i32)->i32 {
    *seed=seed.wrapping_mul(196314165).wrapping_add(907633515);
    *seed
}

fn synth(mem:&mut [i32;16],coef:&[i32],res:i32,gain:i32)->i32{
    let mut pred=coef.len() as i32/2;
    for (&v,&a) in mem.iter().rev().zip(coef){pred+=mul(v,a);}
    let value=res.saturating_add(pred.clamp(i32::MIN>>4,i32::MAX>>4)<<4);
    mem.rotate_left(1);
    mem[15]=value;
    ((mul(value,gain)+128)>>8).clamp(-32768,32767)
}

#[derive(Default)]
pub(super) struct Plc {
    pub losses:usize,pub signal:usize,pub lag:usize,
    pitch:i32,ltp:i32,scale:i32,coeff:Vec<i32>,gains:[i32;2],
    exc:Vec<i32>,length:usize,seed:i32,rand_scale:i32,
    energy:(i32,u32),
    noise:Vec<i32>,smooth:Vec<i32>,level:i32,noise_seed:i32,mem:[i32;16],
}
impl Plc {
    pub fn update(&mut self,signal:usize,gains:&[i32],exc:&[i32],lpc:&[i32],nlsf:&[i32],
                  lags:[usize;4],sums:[i32;4],scale:i32,out:&mut [i32]){
        let sub=gains.len();
        let size=exc.len()/sub;
        if self.exc.is_empty(){
            self.exc=vec![0;320];
            self.noise=vec![0;320];
            self.noise_seed=3176576;
            let step=32767/(lpc.len() as i32+1);
            self.smooth=(1..=lpc.len()).map(|i|i as i32*step).collect();
            self.pitch=(exc.len() as i32)<<7;
        }
        self.signal=signal;
        self.length=exc.len();
        self.exc[..exc.len()].copy_from_slice(exc);
        self.gains.copy_from_slice(&gains[sub-2..]);
        self.coeff=lpc.to_vec();
        self.scale=scale;
        self.ltp=0;
        if signal==2 {
            for j in 0..sub {
                if j*size>=lags[sub-1]{break}
                let i=sub-1-j;
                if sums[i]>self.ltp {
                    self.ltp=sums[i];
                    self.pitch=(lags[i] as i32)<<8;
                }
            }
            if self.ltp<11469 {
                let factor=(11469<<10)/self.ltp.max(1);
                self.ltp=self.ltp*(factor as i16 as i32)>>10;
            }else if self.ltp>15565 {
                self.ltp=self.ltp*((15565<<14)/self.ltp)>>14;
            }
        }else{self.pitch=(18*size as i32/5)<<8;}
        if signal==0 {
            for (x,&v) in self.smooth.iter_mut().zip(nlsf){*x+=mul(v-*x,16348);}
            let mut best=0;
            for i in 0..sub {
                if gains[i]>gains[best] {best=i;}
                self.level+=mul(gains[i]-self.level,4634);
            }
            self.noise.copy_within(0..exc.len()-size,size);
            self.noise[..size].copy_from_slice(&exc[best*size..(best+1)*size]);
        }
        self.mem[..lpc.len()].fill(0);
        if self.losses!=0 {
            let (mut e,s)=power(out);
            let (mut prev,p)=self.energy;
            prev>>=s.saturating_sub(p);
            e>>=p.saturating_sub(s);
            if e>prev {
                let lz=prev.leading_zeros()-1;
                let frac=(prev<<lz)/(e>>24u32.saturating_sub(lz)).max(1);
                let mut g=sqrt_approx(frac)<<4;
                let slope=((65536-g)/out.len() as i32)<<2;
                for x in out {
                    *x=mul(g,*x);
                    g+=slope;
                    if g>65536{break}
                }
            }
        }
        self.losses=0;
    }

    fn comfort(&mut self,x:&mut [i32]){
        let v=mul(self.rand_scale,self.gains[1]);
        let g=self.level;
        let gain=if v>=1<<21||g>1<<23 {
            sqrt_approx((g>>16)*(g>>16)-(((v>>16)*(v>>16))<<5))<<16
        }else{sqrt_approx(mul(g,g)-(mul(v,v)<<5))<<8};
        let mut mask=255;
        while mask>x.len(){mask>>=1;}
        let a=nlsf::to_lpc(&self.smooth);
        for v in x {
            let j=(random(&mut self.noise_seed)>>24) as usize&mask;
            let noise=synth(&mut self.mem,&a,self.noise[j],gain>>6);
            *v=(*v+noise).clamp(-32768,32767);
        }
    }
}

impl State {
    pub(super) fn lost(&mut self,n:usize)->Vec<i32>{
        let p=&mut self.plc;
        if p.exc.is_empty(){return vec![0;n]}
        let size=5*self.fs;
        let mut powers=[(0,0);2];
        for k in 0..2 {
            let start=n-2*size+k*size;
            let buf:Vec<_>=p.exc[start..start+size].iter().map(|&v|(mul(v,p.gains[k]>>6)>>8).clamp(-32768,32767)).collect();
            powers[k]=power(&buf);
        }
        let [(a,b),(c,d)]=powers;
        let offset=(if a>>d<c>>b {p.length-size}else{p.length}).saturating_sub(128);
        let j=p.losses.min(1);
        let harm=[32440,31130][j];
        let mut atten=if p.signal==2 {[31130,26214][j]}else{[32440,29491][j]};
        expand(&mut p.coeff,64881);
        if p.losses==0 {
            p.rand_scale=16384;
            if p.signal==2 {
                p.rand_scale=(16384-p.ltp).max(3277)*p.scale>>14;
            }else{
                let down=nlsf::inv_gain(&p.coeff).clamp(1<<22,1<<27)<<3;
                atten=mul(down,atten)>>14;
            }
        }
        let mut lag=((p.pitch+128)>>8) as usize;
        let mem=self.history.len();
        let mut ltp=vec![0;mem];
        let inv=nlsf::inverse(p.gains[1],46).min(i32::MAX>>1);
        for i in mem-lag-2..mem {
            let mut v=self.history[i]<<12;
            for (j,&a) in p.coeff.iter().enumerate(){v=v.wrapping_sub(a*self.history[i-j-1]);}
            ltp[i]=mul(inv,((v+2048)>>12).clamp(-32768,32767));
        }
        for _ in 0..n/size {
            for _ in 0..size {
                let pred=2+mul(ltp[ltp.len()-lag],p.ltp);
                let index=((random(&mut p.seed)>>25)&127) as usize;
                ltp.push((pred+mul(p.exc[offset+index],p.rand_scale))<<2);
            }
            p.ltp=p.ltp*harm>>15;
            if p.signal!=0 {p.rand_scale=p.rand_scale*atten>>15;}
            p.pitch=(p.pitch+mul(p.pitch,655)).min((18*self.fs as i32)<<8);
            lag=((p.pitch+128)>>8) as usize;
        }
        p.lag=lag;
        let mut out:Vec<_>=ltp[mem..].iter().map(|&v|synth(&mut self.lpc,&p.coeff,v,p.gains[1]>>6)).collect();
        self.history.drain(..n);
        self.history.extend_from_slice(&out);
        p.losses+=1;
        p.comfort(&mut out);
        p.energy=power(&out);
        out
    }
}
