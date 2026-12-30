/********************************************************************
 *                                                                  *
 * THIS FILE IS PART OF THE OggVorbis SOFTWARE CODEC SOURCE CODE.   *
 * USE, DISTRIBUTION AND REPRODUCTION OF THIS LIBRARY SOURCE IS     *
 * GOVERNED BY A BSD-STYLE SOURCE LICENSE INCLUDED WITH THIS SOURCE *
 * IN 'COPYING'. PLEASE READ THESE TERMS BEFORE DISTRIBUTING.       *
 *                                                                  *
 * THE OggVorbis SOURCE CODE IS (C) COPYRIGHT 1994-2015             *
 * by the Xiph.Org Foundation https://xiph.org/                     *
 *                                                                  *
 ********************************************************************

 function: floor backend 0 implementation

 ********************************************************************/
// external/vorbis/vorbis_floor0.cpp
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

  function: LSP (also called LSF) conversion routines

  The LSP generation code is taken (with minimal modification and a
  few bugfixes) from "On the Computation of the LSP Frequencies" by
  Joseph Rothweiler (see http://www.rothweiler.us for contact info).

  The paper is available at:

  https://web.archive.org/web/20110810174000/http://home.myfairpoint.net/vzenxj75/myown1/joe/lsf/index.html

 ********************************************************************/
// external/vorbis/vorbis_lsp.cpp

use super::{bits::{Bits,ilog},book::Book};

pub struct Floor0 {
    order:usize,rate:f32,bark:usize,bits:usize,db:f32,books:Vec<usize>,
}

fn to_bark(n:f32)->f32 {
    13.1f32.mul_add((0.00074*n).atan(),2.24*(n*n*1.85e-8).atan())+1e-4*n
}

impl Floor0 {
    pub fn unpack(b:&mut Bits,all:&[Book])->Option<Self>{
        let order=b.read(8)?;
        let rate=b.read(16)? as f32;
        let bark=b.read(16)?;
        let bits=b.read(6)?;
        let db=b.read(8)? as f32;
        if order==0 || rate==0. || bark==0 {return None}
        let mut books=Vec::new();
        for _ in 0..=b.read(4)? {
            let i=b.read(8)?;
            let book=all.get(i)?;
            if book.dim==0||book.values.is_empty(){return None}
            books.push(i);
        }
        Some(Self{order,rate,bark,bits,db,books})
    }

    pub fn inverse1(&self,b:&mut Bits,all:&[Book])->Option<Vec<f32>>{
        let raw=b.read(self.bits)?;
        if raw==0{return None}
        let amp=raw as f32/((1usize<<self.bits)-1) as f32*self.db;
        let i=b.read(ilog(self.books.len()))?;
        let book=&all[*self.books.get(i)?];
        let mut last=0.;
        let mut lsp=Vec::new();
        while lsp.len()<self.order {
            for &x in book.vector(b)?.iter().take(self.order-lsp.len()){lsp.push(x+last);}
            last=*lsp.last()?;
        }
        lsp.push(amp);
        Some(lsp)
    }

    pub fn inverse2(&self,memo:&[f32],pcm:&mut [f32]){
        let scale=self.bark as f32/to_bark(self.rate/2.);
        let step=self.rate/2./pcm.len() as f32;
        let map:Vec<_>=(0..pcm.len()).map(|i|{
            ((to_bark(step*i as f32)*scale).floor() as usize).min(self.bark-1)
        }).collect();
        let wdel=(std::f64::consts::PI/self.bark as f64) as f32;
        let lsp:Vec<_>=memo[..self.order].iter().map(|x|2.*x.cos()).collect();
        let mut i=0;
        while i<pcm.len() {
            let k=map[i];
            let w=2.*(wdel*k as f32).cos();
            let (mut p,mut q)=(0.5,0.5);
            for pair in lsp.chunks_exact(2) {q*=w-pair[0];p*=w-pair[1];}
            if self.order%2==1 {
                q*=w-lsp[self.order-1];
                p*=p*(-w).mul_add(w,4.);
                q*=q;
            }else{
                p*=p*(2.-w);
                q*=q*(2.+w);
            }
            let gain=((memo[self.order]/(p+q).sqrt()-self.db)*0.11512925).exp();
            while i<pcm.len()&&map[i]==k {pcm[i]*=gain;i+=1;}
        }
    }
}
