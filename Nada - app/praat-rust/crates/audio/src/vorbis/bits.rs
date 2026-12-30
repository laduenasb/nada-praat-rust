/********************************************************************
 *                                                                  *
 * THIS FILE IS PART OF THE Ogg CONTAINER SOURCE CODE.              *
 * USE, DISTRIBUTION AND REPRODUCTION OF THIS LIBRARY SOURCE IS     *
 * GOVERNED BY A BSD-STYLE SOURCE LICENSE INCLUDED WITH THIS SOURCE *
 * IN 'COPYING'. PLEASE READ THESE TERMS BEFORE DISTRIBUTING.       *
 *                                                                  *
 * THE OggVorbis SOURCE CODE IS (C) COPYRIGHT 1994-2014             *
 * by the Xiph.Org Foundation http://www.xiph.org/                  *
 *                                                                  *
 ********************************************************************

  function: packing variable sized words into an octet stream

 ********************************************************************/
// external/vorbis/ogg_bitwise.cpp

pub struct Bits<'a> { pub data:&'a [u8], pub pos:usize }

impl<'a> Bits<'a> {
    pub fn new(data:&'a [u8]) -> Self { Self {data,pos:0} }
    pub fn read(&mut self,n:usize) -> Option<usize> {
        if n>32 || self.pos+n>self.data.len()*8 { return None; }
        if n==0 {return Some(0);}
        let off=self.pos%8;
        let i=self.pos/8;
        self.pos+=n;
        if n+off<=8 { return Some((self.data[i] as usize>>off)&((1<<n)-1)); }
        let mut x=0usize;
        for (j,&b) in self.data[i..self.pos.div_ceil(8)].iter().enumerate() {
            x|=(b as usize)<<(8*j);
        }
        Some((x>>off)&((1<<n)-1))
    }
    pub fn skip(&mut self,n:usize) -> Option<()> {
        self.pos=self.pos.checked_add(n)?;
        (self.pos<=self.data.len()*8).then_some(())
    }
}
pub fn ilog(n:usize)->usize { (usize::BITS-n.leading_zeros()) as usize }
