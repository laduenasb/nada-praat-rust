/********************************************************************
 *                                                                  *
 * THIS FILE IS PART OF THE OggVorbis SOFTWARE CODEC SOURCE CODE.   *
 * USE, DISTRIBUTION AND REPRODUCTION OF THIS LIBRARY SOURCE IS     *
 * GOVERNED BY A BSD-STYLE SOURCE LICENSE INCLUDED WITH THIS SOURCE *
 * IN 'COPYING'. PLEASE READ THESE TERMS BEFORE DISTRIBUTING.       *
 *                                                                  *
 * THE OggVorbis SOURCE CODE IS (C) COPYRIGHT 1994-2010             *
 * by the Xiph.Org Foundation https://xiph.org/                     *
 *                                                                  *
 ********************************************************************

 function: residue backend 0, 1 and 2 implementation

 ********************************************************************/
// external/vorbis/vorbis_res0.cpp

use super::{bits::{Bits,ilog},book::Book};

pub struct Residue {
    kind:usize,begin:usize,end:usize,group:usize,phrase:usize,
    stages:usize,books:Vec<[Option<usize>;8]>,
}
impl Residue {
    pub fn unpack(b:&mut Bits,all:&[Book])->Option<Self>{
        let kind=b.read(16)?;
        if kind>2{return None}
        let begin=b.read(24)?;
        let end=b.read(24)?;
        let group=b.read(24)?+1;
        let parts=b.read(6)?+1;
        let phrase=b.read(8)?;
        let mut masks=Vec::new();
        let mut stages=0;
        for _ in 0..parts {
            let mut mask=b.read(3)?;
            if b.read(1)?!=0 {mask|=b.read(5)?<<3}
            stages=stages.max(ilog(mask));
            masks.push(mask);
        }
        let mut books=vec![[None;8];parts];
        for (i,m) in masks.into_iter().enumerate(){
            for j in 0..8 {
                if m&(1<<j)!=0 {
                    let k=b.read(8)?;
                    if all.get(k)?.values.is_empty(){return None}
                    books[i][j]=Some(k);
                }
            }
        }
        let p=all.get(phrase)?;
        if p.dim==0||parts.saturating_pow(p.dim as u32)>p.entries{return None}
        Some(Self{kind,begin,end,group,phrase,stages,books})
    }

    pub fn inverse(&self,b:&mut Bits,all:&[Book],pcm:&mut [Vec<f32>],active:&[bool],mut ch:Vec<usize>)->Option<()> {
        if !ch.iter().any(|&i|active[i]){return Some(())}
        let inter=self.kind==2;
        if !inter {ch.retain(|&i|active[i]);}
        let streams=if inter {1}else{ch.len()};
        let stride=if inter {ch.len()}else{1};
        let end=self.end.min(pcm[0].len()*stride);
        let parts=end.saturating_sub(self.begin)/self.group;
        let phrase=&all[self.phrase];
        let mut classes=vec![vec![0;parts];streams];
        for stage in 0..self.stages {
            for start in (0..parts).step_by(phrase.dim) {
                if stage==0 {
                    for row in &mut classes {
                        let mut word=phrase.decode(b)?;
                        for j in (0..phrase.dim).rev(){
                            if start+j<parts {row[start+j]=word%self.books.len();}
                            word/=self.books.len();
                        }
                        if word!=0{return None}
                    }
                }
                for j in start..parts.min(start+phrase.dim) {
                    let off=self.begin+j*self.group;
                    for c in 0..streams {
                        let Some(k)=self.books[classes[c][j]][stage] else {continue};
                        let book=&all[k];
                        if self.kind==0 {
                            let step=self.group/book.dim;
                            let mut vectors=Vec::new();
                            for _ in 0..step {vectors.push(book.vector(b)?);}
                            for (i,v) in vectors.iter().enumerate(){
                                for (m,&x) in v.iter().enumerate(){pcm[ch[c]][off+m*step+i]+=x;}
                            }
                        } else {
                            let mut i=off/stride*stride;
                            let stop=(off+self.group)/stride*stride;
                            while i<stop {
                                for &x in book.vector(b)? {
                                    if i==stop {break}
                                    pcm[ch[if inter {i%stride}else{c}]][i/stride]+=x;
                                    i+=1;
                                }
                            }
                        }
                    }
                }
            }
        }
        Some(())
    }
}
