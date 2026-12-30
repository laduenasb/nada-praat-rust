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

 function: basic codebook pack/unpack/code/decode operations

 ********************************************************************/
// external/vorbis/vorbis_codebook.cpp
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

 function: basic shared codebook operations

 ********************************************************************/
// external/vorbis/vorbis_sharedbook.cpp

use super::bits::{Bits,ilog};

pub struct Book {
    pub dim:usize,
    pub entries:usize,
    words:Vec<(u32,usize,u8)>,
    pub values:Vec<f32>,
}

fn float32_unpack(v:usize)->f32 {
    let m=(v&0x1fffff) as f32;
    let e=((v>>21)&1023) as i32-788;
    (if v>>31!=0 {-m} else {m})*2f32.powi(e.clamp(-63,63))
}

fn make_words(lengths:&[usize])->Option<Vec<(u32,usize,u8)>> {
    let mut marker=[0u32;33];
    let mut words=Vec::new();
    for (i,&l) in lengths.iter().enumerate() {
        if l==0 {continue}
        let mut entry=marker[l];
        if l<32 && entry>>l!=0 {return None}
        words.push((entry<<(32-l),i,l as u8));
        for j in (1..=l).rev() {
            if marker[j]&1!=0 {
                marker[j]=if j==1 {marker[1]+1} else {marker[j-1]<<1};
                break;
            }
            marker[j]=marker[j].wrapping_add(1);
        }
        for j in l+1..33 {
            if marker[j]>>1!=entry {break}
            entry=marker[j];
            marker[j]=marker[j-1]<<1;
        }
    }
    if !(words.len()==1 && marker[2]==2) {
        for j in 1..33 {if marker[j]&(u32::MAX>>(32-j))!=0{return None}}
    }
    words.sort_unstable();
    Some(words)
}

impl Book {
    pub fn unpack(b:&mut Bits, budget:&mut usize)->Option<Self> {
        if b.read(24)?!=0x564342 {return None}
        let dim=b.read(16)?;
        let entries=b.read(24)?;
        if ilog(dim)+ilog(entries)>24 {return None}
        *budget=budget.checked_sub(entries)?;
        let mut lengths=Vec::new();
        if b.read(1)?==0 {
            let sparse=b.read(1)?!=0;
            if (entries*if sparse {1}else{5}).div_ceil(8)>b.data.len()-b.pos.div_ceil(8){return None}
            for _ in 0..entries {
                lengths.push(if !sparse||b.read(1)?!=0 {b.read(5)?+1}else{0});
            }
        } else {
            let mut l=b.read(5)?+1;
            while lengths.len()<entries {
                let left=entries-lengths.len();
                let n=b.read(ilog(left))?;
                if l>32||n>left||n>1<<l {return None}
                lengths.resize(lengths.len()+n,l);
                l+=1;
            }
        }
        let words=make_words(&lengths)?;
        let mut values=Vec::new();
        let map=b.read(4)?;
        if map>2 {return None}
        if map!=0 {
            let min=float32_unpack(b.read(32)?);
            let delta=float32_unpack(b.read(32)?);
            let width=b.read(4)?+1;
            let seq=b.read(1)?!=0;
            *budget=budget.checked_sub(entries*dim)?;
            let n=if map==2 {entries*dim} else if dim==0 || entries==0 {0} else {
                let mut n=(entries as f32).powf(1.0/dim as f32) as usize;
                while n.saturating_pow(dim as u32)>entries {n-=1}
                while (n+1).saturating_pow(dim as u32)<=entries {n+=1}
                n
            };
            let mut q=Vec::new();
            for _ in 0..n { q.push(b.read(width)? as f32); }
            for i in 0..entries {
                let mut idx=i;
                let mut last=0.;
                for j in 0..dim {
                    let k=if map==1 {let k=idx%n;idx/=n;k} else {i*dim+j};
                    let val=q[k].mul_add(delta,min)+last;
                    values.push(val);
                    if seq {last=val;}
                }
            }
        }
        Some(Self {dim,entries,words,values})
    }

    pub fn decode(&self,b:&mut Bits)->Option<usize>{
        let n=(b.data.len()*8-b.pos).min(32);
        let start=b.pos;
        let code=(b.read(n)? as u32).reverse_bits();
        let i=self.words.partition_point(|w|w.0<=code).checked_sub(1)?;
        let (_,entry,len)=self.words[i];
        if len as usize>n {return None}
        b.pos=start+len as usize;
        Some(entry)
    }
    pub fn vector(&self,b:&mut Bits)->Option<&[f32]>{
        let i=self.decode(b)?*self.dim;
        self.values.get(i..i+self.dim)
    }
}
