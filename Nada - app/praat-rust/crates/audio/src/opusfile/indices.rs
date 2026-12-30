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
// external/opusfile/opus/silk/decode_indices.c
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
// external/opusfile/opus/silk/NLSF_unpack.c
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
// external/opusfile/opus/silk/decode_pulses.c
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
// external/opusfile/opus/silk/shell_coder.c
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
// external/opusfile/opus/silk/code_signs.c

use super::{tables::*,entdec::Decoder};
#[derive(Default)]
pub struct Indices {
    pub signal:usize,pub offset:usize,pub gains:[i32;4],
    pub cb:usize,pub pred:[i32;16],pub residual:[i32;16],
    pub interp:i32,pub lag:i32,pub contour:usize,pub per:usize,
    pub ltp:[usize;4],pub scale:usize,pub seed:i32,
}
impl Indices {
    pub fn decode(d:&mut Decoder,vad:bool,fs:usize,sub:usize,prev:Option<&Self>,no_scale:bool)->Self {
        let mut a=Self::default();
        let ix=if vad {2+d.icdf(&TYPE_OFFSET_VAD_ICDF,8)}else{d.icdf(&TYPE_OFFSET_NO_VAD_ICDF,8)};
        a.signal=ix>>1;
        a.offset=ix&1;
        for i in 0..sub {
            a.gains[i]=if i==0&&prev.is_none(){
                8*d.icdf(&GAIN_ICDF[a.signal*8..],8)+d.icdf(&UNIFORM8_ICDF,8)
            }else{d.icdf(&DELTA_GAIN_ICDF,8)} as i32;
        }
        let (order,cb1,select,cb2,pred):(_,_,&[i32],_,&[i32])=if fs==16 {
            (16,&NLSF_CB1_ICDF_WB,&NLSF_CB2_SELECT_WB,&NLSF_CB2_ICDF_WB,&NLSF_PRED_WB_Q8)
        }else{
            (10,&NLSF_CB1_ICDF_NB_MB,&NLSF_CB2_SELECT_NB_MB,&NLSF_CB2_ICDF_NB_MB,&NLSF_PRED_NB_MB_Q8)
        };
        a.cb=d.icdf(&cb1[(a.signal>>1)*32..],8);
        for i in 0..order {
            let entry=(select[(a.cb*order+i)/2] as usize)>>(4*(i%2));
            a.pred[i]=pred[i+(entry&1)*(order-1)];
            let mut x=d.icdf(&cb2[((entry>>1)&7)*9..],8) as i32;
            if x==0 {x-=d.icdf(&NLSF_EXT_ICDF,8) as i32;}
            else if x==8 {x+=d.icdf(&NLSF_EXT_ICDF,8) as i32;}
            a.residual[i]=x-4;
        }
        a.interp=if sub==4 {d.icdf(&NLSF_INTERPOLATION_FACTOR_ICDF,8) as i32}else{4};
        if a.signal==2 {
            let delta=prev.filter(|p|p.signal==2).map_or(0,|_|d.icdf(&PITCH_DELTA_ICDF,8));
            a.lag=if delta!=0 {prev.unwrap().lag+delta as i32-9}else{
                let low:&[u8]=match fs {8=>&UNIFORM4_ICDF,12=>&UNIFORM6_ICDF,_=>&UNIFORM8_ICDF};
                (d.icdf(&PITCH_LAG_ICDF,8)*(fs/2)+d.icdf(low,8)) as i32
            };
            a.contour=d.icdf(match (fs,sub){
                (8,2)=>&PITCH_CONTOUR_10_MS_NB_ICDF,(8,_)=>&PITCH_CONTOUR_NB_ICDF,
                (_,2)=>&PITCH_CONTOUR_10_MS_ICDF,_=>&PITCH_CONTOUR_ICDF,
            },8);
            a.per=d.icdf(&LTP_PER_INDEX_ICDF,8);
            let table:&[u8]=match a.per {0=>&LTP_GAIN_ICDF_0,1=>&LTP_GAIN_ICDF_1,_=>&LTP_GAIN_ICDF_2};
            for i in 0..sub {a.ltp[i]=d.icdf(table,8);}
            if prev.is_none()&&!no_scale{a.scale=d.icdf(&LTPSCALE_ICDF,8);}
        }
        a.seed=d.icdf(&UNIFORM4_ICDF,8) as i32;
        a
    }

    pub fn pulses(&self,d:&mut Decoder,n:usize)->Vec<i32>{
        let rate=d.icdf(&RATE_LEVELS_ICDF[(self.signal>>1)*9..],8);
        let blocks=n.div_ceil(16);
        let mut sums=vec![0;blocks];
        let mut shifts=vec![0;blocks];
        for i in 0..blocks {
            sums[i]=d.icdf(&PULSES_PER_BLOCK_ICDF[rate*18..],8);
            while sums[i]==17 {
                shifts[i]+=1;
                sums[i]=d.icdf(&PULSES_PER_BLOCK_ICDF[162+usize::from(shifts[i]==10)..],8);
            }
        }
        let mut out=vec![0;blocks*16];
        for (i,x) in out.chunks_exact_mut(16).enumerate(){shell(d,x,sums[i]);}
        for (i,x) in out.chunks_exact_mut(16).enumerate(){
            for q in x {for _ in 0..shifts[i] {*q=2* *q+d.icdf(&LSB_ICDF,8) as i32;}}
        }
        let off=7*(self.offset+2*self.signal);
        for (i,x) in out.chunks_exact_mut(16).enumerate(){
            let cdf=[SIGN_ICDF[off+sums[i].min(6)],0];
            for q in x {if *q>0&&d.icdf(&cdf,8)==0 {*q= -*q;}}
        }
        out.truncate(n);
        out
    }
}

fn shell(d:&mut Decoder,x:&mut [i32],sum:usize) {
    if sum==0{return}
    if x.len()==1 {x[0]=sum as i32;return}
    let table=match x.len(){16=>&SHELL_CODE_TABLE3,8=>&SHELL_CODE_TABLE2,4=>&SHELL_CODE_TABLE1,_=>&SHELL_CODE_TABLE0};
    let left=d.icdf(&table[SHELL_CODE_TABLE_OFFSETS[sum] as usize..],8);
    let (a,b)=x.split_at_mut(x.len()/2);
    shell(d,a,left);shell(d,b,sum-left);
}
