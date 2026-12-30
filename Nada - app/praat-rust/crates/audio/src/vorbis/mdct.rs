/********************************************************************
 *                                                                  *
 * THIS FILE IS PART OF THE OggVorbis SOFTWARE CODEC SOURCE CODE.   *
 * USE, DISTRIBUTION AND REPRODUCTION OF THIS LIBRARY SOURCE IS     *
 * GOVERNED BY A BSD-STYLE SOURCE LICENSE INCLUDED WITH THIS SOURCE *
 * IN 'COPYING'. PLEASE READ THESE TERMS BEFORE DISTRIBUTING.       *
 *                                                                  *
 * THE OggVorbis SOURCE CODE IS (C) COPYRIGHT 1994-2009             *
 * by the Xiph.Org Foundation https://xiph.org/                     *
 *                                                                  *
 ********************************************************************

 function: normalized modified discrete cosine transform
           power of two length transform only [64 <= n ]

 Original algorithm adapted long ago from _The use of multirate filter
 banks for coding of high quality digital audio_, by T. Sporer,
 K. Brandenburg and B. Edler, collection of the European Signal
 Processing Conference (EUSIPCO), Amsterdam, June 1992, Vol.1, pp
 211-214

 The below code implements an algorithm that no longer looks much like
 that presented in the paper, but the basic structure remains if you
 dig deep enough to see it.

 This module DOES NOT INCLUDE code to generate/apply the window
 function.  Everybody has their own weird favorite including me... I
 happen to like the properties of y=sin(.5PI*sin^2(x)), but others may
 vehemently disagree.

 ********************************************************************/
// external/vorbis/vorbis_mdct.cpp

const C1:f32=0.92387953251128675613;
const C2:f32=0.70710678118654752441;
const C3:f32=0.38268343236508977175;
fn butterfly8(x:&mut [f32]){
 let mut r0 = x[6] + x[2];
 let mut r1 = x[6] - x[2];
 let mut r2 = x[4] + x[0];
 let r3 = x[4] - x[0];
 x[6] = r0 + r2;
 x[4] = r0 - r2;
 r0 = x[5] - x[1];
 r2 = x[7] - x[3];
 x[0] = r1 + r0;
 x[2] = r1 - r0;
 r0 = x[5] + x[1];
 r1 = x[7] + x[3];
 x[3] = r2 + r3;
 x[1] = r2 - r3;
 x[7] = r1 + r0;
 x[5] = r1 - r0;
 }
fn butterfly16(x:&mut [f32]){
 let mut r0 = x[1] - x[9];
 let mut r1 = x[0] - x[8];
 x[8] += x[0];
 x[9] += x[1];
 x[0] = (r0 + r1) * C2;
 x[1] = (r0 - r1) * C2;
 r0 = x[3] - x[11];
 r1 = x[10] - x[2];
 x[10] += x[2];
 x[11] += x[3];
 x[2] = r0;
 x[3] = r1;
 r0 = x[12] - x[4];
 r1 = x[13] - x[5];
 x[12] += x[4];
 x[13] += x[5];
 x[4] = (r0 - r1) * C2;
 x[5] = (r0 + r1) * C2;
 r0 = x[14] - x[6];
 r1 = x[15] - x[7];
 x[14] += x[6];
 x[15] += x[7];
 x[6] = r0;
 x[7] = r1;
 butterfly8(x);
 butterfly8(&mut x[8..]);
 }
fn butterfly32(x:&mut [f32]){
 let mut r0 = x[30] - x[14];
 let mut r1 = x[31] - x[15];
 x[30] += x[14];
 x[31] += x[15];
 x[14] = r0;
 x[15] = r1;
 r0 = x[28] - x[12];
 r1 = x[29] - x[13];
 x[28] += x[12];
 x[29] += x[13];
 x[12] = r0.mul_add(C1,-r1*C3);
 x[13] = r0.mul_add(C3,r1*C1);
 r0 = x[26] - x[10];
 r1 = x[27] - x[11];
 x[26] += x[10];
 x[27] += x[11];
 x[10] = ( r0 - r1 ) * C2;
 x[11] = ( r0 + r1 ) * C2;
 r0 = x[24] - x[8];
 r1 = x[25] - x[9];
 x[24] += x[8];
 x[25] += x[9];
 x[8] = r0.mul_add(C3,-r1*C1);
 x[9] = r1.mul_add(C3,r0*C1);
 r0 = x[22] - x[6];
 r1 = x[7] - x[23];
 x[22] += x[6];
 x[23] += x[7];
 x[6] = r1;
 x[7] = r0;
 r0 = x[4] - x[20];
 r1 = x[5] - x[21];
 x[20] += x[4];
 x[21] += x[5];
 x[4] = r1.mul_add(C1,r0*C3);
 x[5] = r1.mul_add(C3,-r0*C1);
 r0 = x[2] - x[18];
 r1 = x[3] - x[19];
 x[18] += x[2];
 x[19] += x[3];
 x[2] = ( r1 + r0 ) * C2;
 x[3] = ( r1 - r0 ) * C2;
 r0 = x[0] - x[16];
 r1 = x[1] - x[17];
 x[16] += x[0];
 x[17] += x[1];
 x[0] = r1.mul_add(C3,r0*C1);
 x[1] = r1.mul_add(C1,-r0*C3);
 butterfly16(x);
 butterfly16(&mut x[16..]);
 }

pub struct Mdct {n:usize,t:Vec<f32>,bit:Vec<usize>}

impl Mdct {
    pub fn new(n:usize)->Self {
        let mut t=vec![0.;n+n/4];
        let theta=std::f64::consts::PI/n as f64;
        for i in 0..n/4 {
            let a=theta*(4*i) as f64;
            let b=theta*0.5*(2*i+1) as f64;
            t[2*i]=a.cos() as f32;
            t[2*i+1]=-a.sin() as f32;
            t[n/2+2*i]=b.cos() as f32;
            t[n/2+2*i+1]=b.sin() as f32;
        }
        let mut bit=Vec::new();
        for i in 0..n/8 {
            let a=theta*(4*i+2) as f64;
            t[n+2*i]=(0.5*a.cos()) as f32;
            t[n+2*i+1]=(-0.5*a.sin()) as f32;
            let acc=i.reverse_bits()>>(usize::BITS-n.ilog2()+1);
            bit.push(n/2-2-acc);
            bit.push(acc);
        }
        Self{n,t,bit}
    }
    fn butterflies(&self,x:&mut [f32]){
        let mut points=x.len();
        let mut stride=4;
        while points>32 {
            for chunk in x.chunks_exact_mut(points){
                for (j,k) in (0..points/2).step_by(2).rev().enumerate(){
                    let h=k+points/2;
                    let r0=chunk[h]-chunk[k];
                    let r1=chunk[h+1]-chunk[k+1];
                    chunk[h]+=chunk[k];
                    chunk[h+1]+=chunk[k+1];
                    let t=&self.t[j*stride..];
                    chunk[k]=r1.mul_add(t[1],r0*t[0]);
                    chunk[k+1]=r1.mul_add(t[0],-r0*t[1]);
                }
            }
            points/=2;
            stride*=2;
        }
        for chunk in x.chunks_exact_mut(32){butterfly32(chunk);}
    }

    fn bitreverse(&self,out:&mut [f32]){
        let (w,x)=out.split_at_mut(self.n/2);
        for i in (0..self.n/4).step_by(2){
            let a=self.bit[i];
            let b=self.bit[i+1];
            let t=&self.t[self.n+i..];
            let r0=x[a+1]-x[b+1];
            let r1=x[a]+x[b];
            let r2=r1.mul_add(t[0],r0*t[1]);
            let r3=r1.mul_add(t[1],-r0*t[0]);
            let r0=(x[a+1]+x[b+1])*0.5;
            let r1=(x[a]-x[b])*0.5;
            let j=self.n/2-2-i;
            w[i]=r0+r2;w[j]=r0-r2;
            w[i+1]=r1+r3;w[j+1]=r3-r1;
        }
    }

    pub fn backward(&self,input:&[f32])->Vec<f32>{
        let n=self.n;
        let h=n/2;
        let q=n/4;
        let mut x=vec![0.;n];
        let t=&self.t;
        for i in (0..q).step_by(2){
            let k=i*2;
            let j=h+i;
            let u=h-i-2;
            x[j]=(-input[k+3]).mul_add(t[u+1],-input[k+1]*t[u]);
            x[j+1]=input[k+1].mul_add(t[u+1],-input[k+3]*t[u]);
            let j=n-2-i;
            x[j]=input[k].mul_add(t[i+1],input[k+2]*t[i]);
            x[j+1]=input[k].mul_add(t[i],-input[k+2]*t[i+1]);
        }
        self.butterflies(&mut x[h..]);
        self.bitreverse(&mut x);
        for i in 0..q {
            let k=2*i;
            x[h+q-1-i]=x[k].mul_add(t[h+k+1],-x[k+1]*t[h+k]);
            x[h+q+i]=-x[k].mul_add(t[h+k],x[k+1]*t[h+k+1]);
        }
        for i in 0..q {
            x[i]=x[h+i];
            x[h-1-i]=-x[i];
        }
        for i in 0..q {x[h+q-1-i]=x[h+q+i];}
        x
    }
}
