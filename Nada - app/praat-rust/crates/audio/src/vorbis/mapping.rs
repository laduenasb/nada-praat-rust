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

 function: channel mapping 0 implementation

 ********************************************************************/
// external/vorbis/vorbis_mapping0.cpp

use super::{bits::{Bits,ilog},Setup};

pub struct Mapping {coupling:Vec<(usize,usize)>,mux:Vec<usize>,sub:Vec<(usize,usize)>}
impl Mapping {
    pub fn unpack(b:&mut Bits,n:usize,nf:usize,nr:usize)->Option<Self>{
        if b.read(16)?!=0{return None}
        let count=if b.read(1)?!=0 {b.read(4)?+1}else{1};
        let mut coupling=Vec::new();
        if b.read(1)?!=0 {
            for _ in 0..=b.read(8)? {
                let m=b.read(ilog(n-1))?;
                let a=b.read(ilog(n-1))?;
                if m==a||m>=n||a>=n{return None}
                coupling.push((m,a));
            }
        }
        if b.read(2)?!=0{return None}
        let mut mux=vec![0;n];
        if count>1 {
            for k in &mut mux {*k=b.read(4)?;if *k>=count{return None}}
        }
        let mut sub=Vec::new();
        for _ in 0..count {
            b.skip(8)?;
            let f=b.read(8)?;
            let r=b.read(8)?;
            if f>=nf||r>=nr{return None}
            sub.push((f,r));
        }
        Some(Self{coupling,mux,sub})
    }

    pub fn inverse(&self,b:&mut Bits,s:&Setup,n:usize)->Vec<Vec<f32>> {
        let mut pcm=vec![vec![0.;n/2];self.mux.len()];
        let mut memo=Vec::new();
        let mut active=Vec::new();
        for &k in &self.mux {
            let y=s.floors[self.sub[k].0].inverse1(b,&s.books);
            active.push(y.is_some());
            memo.push(y);
        }
        for &(m,a) in &self.coupling {
            if active[m]||active[a] {active[m]=true;active[a]=true;}
        }
        for (k,&(_,r)) in self.sub.iter().enumerate(){
            let ch=(0..pcm.len()).filter(|&c|self.mux[c]==k).collect();
            let _=s.residues[r].inverse(b,&s.books,&mut pcm,&active,ch);
        }
        for &(m,a) in self.coupling.iter().rev(){
            for j in 0..n/2 {
                let mag=pcm[m][j];
                let ang=pcm[a][j];
                let (x,y)=if mag>0. {
                    if ang>0. {(mag,mag-ang)} else {(mag+ang,mag)}
                }else if ang>0. {(mag,mag+ang)}else{(mag-ang,mag)};
                pcm[m][j]=x;pcm[a][j]=y;
            }
        }
        for (c,&k) in self.mux.iter().enumerate(){
            s.floors[self.sub[k].0].inverse2(memo[c].as_ref(),&mut pcm[c]);
        }
        pcm
    }
}
