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

 function: maintain the info structure, info <-> header packets

 ********************************************************************/
// external/vorbis/vorbis_info.cpp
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

 function: stdio-based convenience library for opening/seeking/decoding

 ********************************************************************/
// external/vorbis/vorbisfile.cpp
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

 function: single-block PCM synthesis

 ********************************************************************/
// external/vorbis/vorbis_synthesis.cpp

pub mod ogg;
mod bits;
mod book;
mod floor;
mod floor0;
mod residue;
mod mapping;
use bits::{Bits,ilog};
use ogg::{Packet,Stream,Sync};
use book::Book;
use floor::Floor;
use mapping::Mapping;
use residue::Residue;

#[derive(Debug)]
pub struct Info {pub channels:usize,pub rate:usize,pub blocks:[usize;2],pub samples:usize}
struct Setup {
    books:Vec<Book>,floors:Vec<Floor>,residues:Vec<Residue>,
    maps:Vec<Mapping>,modes:Vec<(usize,usize)>,
}
fn header(p:&Packet,kind:u8)->Option<Bits<'_>> {
    if p.data.first()!=Some(&kind)||p.data.get(1..7)?!=b"vorbis"{return None}
    let mut b=Bits::new(&p.data);
    b.skip(56)?;
    Some(b)
}
fn unpack_info(p:&Packet)->Option<Info>{
    let mut b=header(p,1)?;
    if !p.bos||b.read(32)?!=0{return None}
    let channels=b.read(8)?;
    let rate=b.read(32)?;
    b.skip(96)?;
    let blocks=[1<<b.read(4)?,1<<b.read(4)?];
    if channels==0||rate==0||rate>i32::MAX as usize||blocks[0]<64||blocks[1]<blocks[0]||blocks[1]>8192||b.read(1)?!=1{return None}
    Some(Info{channels,rate,blocks,samples:0})
}
fn unpack_comment(p:&Packet)->Option<()> {
    let mut b=header(p,3)?;
    let vendor=b.read(32)?;
    b.skip(vendor*8)?;
    for _ in 0..b.read(32)? {let len=b.read(32)?;b.skip(len*8)?;}
    (b.read(1)?==1).then_some(())
}
impl Setup {
    fn unpack(p:&Packet,n:usize)->Option<Self> {
        let mut b=header(p,5)?;
        let mut budget=1<<24;
        let mut books=Vec::new();
        for _ in 0..=b.read(8)? {books.push(Book::unpack(&mut b,&mut budget)?);}
        for _ in 0..=b.read(6)? {if b.read(16)?!=0{return None}}
        let mut floors=Vec::new();
        for _ in 0..=b.read(6)? {floors.push(Floor::unpack(&mut b,&books)?);}
        let mut residues=Vec::new();
        for _ in 0..=b.read(6)? {residues.push(Residue::unpack(&mut b,&books)?);}
        let mut maps=Vec::new();
        for _ in 0..=b.read(6)? {maps.push(Mapping::unpack(&mut b,n,floors.len(),residues.len())?);}
        let mut modes=Vec::new();
        for _ in 0..=b.read(6)? {
            let flag=b.read(1)?;
            if b.read(32)?!=0{return None}
            let map=b.read(8)?;
            if map>=maps.len(){return None}
            modes.push((flag,map));
        }
        if b.read(1)?!=1{return None}
        Some(Self{books,floors,residues,maps,modes})
    }
    fn mode<'a>(&self,p:&'a Packet)->Option<(Bits<'a>,usize,usize)> {
        let mut b=Bits::new(&p.data);
        if b.read(1)?!=0{return None}
        let &(w,m)=self.modes.get(b.read(ilog(self.modes.len()-1))?)?;
        Some((b,w,m))
    }
    fn spectrum(&self,p:&Packet,info:&Info)->Option<(usize,Vec<Vec<f32>>)> {
        let (mut b,w,m)=self.mode(p)?;
        if w!=0 {b.skip(2)?}
        Some((w,self.maps[m].inverse(&mut b,self,info.blocks[w])))
    }
}

fn headers(sync:&mut Sync)->Option<(Info,Setup,Stream)> {
    let first=sync.pageout()?.ok()?;
    let mut stream=Stream::new(first.serial);
    stream.pagein(first)?;
    let info=unpack_info(&stream.packetout()?.ok()?)?;
    let mut next=||loop {
        if let Some(p)=stream.packetout(){return p.ok()}
        stream.pagein(sync.pageout()?.ok()?)?;
    };
    unpack_comment(&next()?)?;
    let setup=Setup::unpack(&next()?,info.channels)?;
    Some((info,setup,stream))
}

pub fn analyze(data:&[u8])->Option<Info>{
    let mut sync=Sync::new(data);
    let mut first=None;
    let mut total=0usize;
    loop {
        let (info,setup,mut stream)=headers(&mut sync)?;
        let mut prev=0;
        let mut initial=None;
        let mut last=0;
        let mut accumulated=0;
        let mut ended=false;
        while let Some(result)=sync.pageout(){
            let Ok(page)=result else {continue};
            let eos=page.flags&4!=0;
            let gp=page.granule;
            if stream.pagein(page).is_none(){continue}
            if gp>=0 {last=gp as usize}
            if initial.is_none() {
                while let Some(packet)=stream.packetout(){
                    let Ok(p)=packet else {continue};
                    if let Some((_,w,_))=setup.mode(&p){
                        let n=info.blocks[w];
                        if prev!=0 {accumulated+=(prev+n)/4;}
                        prev=n;
                        if p.granule>=0 {initial=Some((p.granule as usize).saturating_sub(accumulated));}
                    }
                }
            }else{while stream.packetout().is_some(){}}
            if eos{ended=true;break}
        }
        total=total.checked_add(last.saturating_sub(initial.unwrap_or(0)))?;
        first.get_or_insert(info);
        if !ended || !sync.data.starts_with(b"OggS"){break}
    }
    let mut info=first?;
    info.samples=total;
    Some(info)
}

mod window;
mod mdct;
mod block;

pub fn synthesize(data:&[u8],mut chain:impl FnMut(&Info,usize)->Result<(),String>,
                  mut pcm:impl FnMut(&[Vec<f32>])->Result<(),String>,mut warn:impl FnMut(&str))->Result<(),String> {
    let mut sync=Sync::new(data);
    let mut idx=0;
    while !sync.data.is_empty() {
        idx+=1;
        let (info,setup,mut stream)=headers(&mut sync).ok_or("Corrupt secondary header.")?;
        chain(&info,idx)?;
        let mut dsp=block::Dsp::new(&info);
        let mut ended=false;
        while let Some(result)=sync.pageout(){
            let Ok(page)=result else {warn("Corrupt or missing data in Vorbis bitstream; continuing...");continue};
            let eos=page.flags&4!=0;
            let _=stream.pagein(page);
            while let Some(packet)=stream.packetout(){
                let Ok(p)=packet else {continue};
                if let Some(block)=dsp.synthesis(&info,&setup,&p){pcm(&block)?;}
            }
            if eos {ended=true;break}
        }
        if !ended||!sync.data.starts_with(b"OggS"){break}
    }
    Ok(())
}
