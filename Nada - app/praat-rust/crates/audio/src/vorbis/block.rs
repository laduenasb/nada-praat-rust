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

 function: PCM data vector blocking, windowing and dis/reassembly

 Handle windowing, overlap-add, etc of the PCM vectors.  This is made
 more amusing by Vorbis' current two allowed block sizes.

 ********************************************************************/
// external/vorbis/vorbis_block.cpp

use super::{window::WINDOWS,mdct::Mdct,Packet,Setup,Info};
pub struct Dsp {
    transforms:[Mdct;2],
    prev:Vec<Vec<f32>>,
    sequence:usize,
    count:Option<i64>,
    granule:Option<i64>,
}
impl Dsp {
    pub fn new(info:&Info)->Self {
        Self{transforms:info.blocks.map(Mdct::new),prev:Vec::new(),sequence:0,count:None,granule:None}
    }
    pub fn synthesis(&mut self,info:&Info,s:&Setup,p:&Packet)->Option<Vec<Vec<f32>>> {
        let (w,mut pcm)=s.spectrum(p,info)?;
        if self.sequence+1!=p.number {self.granule=None;self.count=None;}
        self.sequence=p.number;
        let half=info.blocks[w]/2;
        let old=self.prev.first().map_or(0,Vec::len);
        let len=if old==0 {0}else{(old+half)/2};
        let mut start=0;
        let mut end=len;
        let count=self.count.map_or(0,|x|x+len as i64);
        self.count=Some(count);
        let predicted=self.granule.map(|x|x.saturating_add(len as i64));
        if p.granule!=-1 {
            let extra=predicted.unwrap_or(count).saturating_sub(p.granule).clamp(0,len as i64) as usize;
            if p.eos {end-=extra;}else if predicted.is_none(){start+=extra;}
            self.granule=Some(p.granule);
        }else{self.granule=predicted;}
        for (c,x) in pcm.iter_mut().enumerate(){
            let mut block=self.transforms[w].backward(x);
            let tail=block.split_off(half);
            if old==0 {self.prev.push(tail);x.clear();continue}
            let mut prev=std::mem::replace(&mut self.prev[c],tail);
            let n=old.min(half);
            let offset=(old-n)/2;
            let shift=(half-n)/2;
            let win=WINDOWS[n.ilog2() as usize-5];
            for i in 0..n {
                prev[offset+i]=prev[offset+i].mul_add(win[n-1-i],block[shift+i]*win[i]);
            }
            if half>old {prev.extend_from_slice(&block[shift+n..]);}
            x.clear();x.extend_from_slice(&prev[start..end]);
        }
        Some(pcm)
    }
}
