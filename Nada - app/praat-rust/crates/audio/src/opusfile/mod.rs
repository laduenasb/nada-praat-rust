/********************************************************************
 *                                                                  *
 * THIS FILE IS PART OF THE libopusfile SOFTWARE CODEC SOURCE CODE. *
 * USE, DISTRIBUTION AND REPRODUCTION OF THIS LIBRARY SOURCE IS     *
 * GOVERNED BY A BSD-STYLE SOURCE LICENSE INCLUDED WITH THIS SOURCE *
 * IN 'COPYING'. PLEASE READ THESE TERMS BEFORE DISTRIBUTING.       *
 *                                                                  *
 * THE libopusfile SOURCE CODE IS (C) COPYRIGHT 1994-2020           *
 * by the Xiph.Org Foundation and contributors https://xiph.org/    *
 *                                                                  *
 ********************************************************************

 function: stdio-based convenience library for opening/seeking/decoding
 last mod: $Id: vorbisfile.c 17573 2010-10-27 14:53:59Z xiphmont $

 ********************************************************************/
// external/opusfile/opusfile.cpp

pub mod info;
pub mod packet;
use info::{Head,Tags};
use crate::vorbis::ogg::{Sync,Stream,Page};

#[derive(Clone,Copy,Debug)]
pub enum Error {NotFormat,Header,Version,Unimplemented,Timestamp,BadLink,BadPacket,Pending}
pub struct Link {
    pub head:Head,
    pub tags:Tags,
    pub serial:u32,
    pub pcm_start:u64,
    pub pcm_end:u64,
    pub samples:usize,
    pub offset:usize,
}

pub struct OpusFile {pub links:Vec<Link>,pub samples:usize}

fn duration(data:&[u8])->Option<usize>{
    let n=packet::nb_frames(data)?*packet::samples_per_frame(data[0],48000);
    (n<=5760).then_some(n)
}
fn next_page<'a>(sync:&mut Sync<'a>)->Option<Page<'a>>{
    loop {if let Ok(p)=sync.pageout()? {return Some(p)}}
}
fn fetch_headers(sync:&mut Sync)->Result<(Head,Tags,Stream,u32),Error>{
    let mut seen=Vec::new();
    let mut found=None;
    let mut page=next_page(sync).ok_or(Error::NotFormat)?;
    while page.flags&2!=0 {
        let serial=page.serial;
        if seen.contains(&serial){return Err(Error::Header)}
        seen.push(serial);
        if found.is_none(){
            let mut stream=Stream::new(serial);
            stream.pagein(page).ok_or(Error::Header)?;
            if let Some(Ok(p))=stream.packetout(){
                match Head::parse(&p.data){
                    Ok(h)=>found=Some((h,stream,serial)),
                    Err(Error::NotFormat)=>(),
                    Err(e)=>return Err(e),
                }
            }
        }
        page=next_page(sync).ok_or(if found.is_some(){Error::Header}else{Error::NotFormat})?;
    }
    let (head,mut stream,serial)=found.ok_or(Error::NotFormat)?;
    loop {
        if page.serial==serial {stream.pagein(page).ok_or(Error::Header)?;}
        if let Some(result)=stream.packetout(){
            let tags=Tags::parse(&result.map_err(|_|Error::Header)?.data)?;
            if stream.packetout().is_some()||stream.has_partial(){return Err(Error::Header)}
            return Ok((head,tags,stream,serial))
        }
        page=next_page(sync).ok_or(Error::Header)?;
        if page.flags&2!=0{return Err(Error::Header)}
    }
}

impl OpusFile {
    pub fn open(data:&[u8])->Result<Self,Error>{
        let mut sync=Sync::new(data);
        let mut links=Vec::new();
        let mut samples=0usize;
        loop {
            let (head,tags,mut stream,serial)=fetch_headers(&mut sync)?;
            let offset=data.len()-sync.data.len();
            let mut start=None;
            let mut end=0;
            loop {
                let save=sync.data;
                let Some(page)=next_page(&mut sync) else {break};
                if page.flags&2!=0 {sync.data=save;break}
                if page.serial!=serial{continue}
                let gp=page.granule as u64;
                let eos=page.flags&4!=0;
                if start.is_none(){
                    stream.pagein(page).ok_or(Error::BadLink)?;
                    let mut total=0;
                    let mut count=0;
                    while let Some(p)=stream.packetout(){
                        if let Ok(p)=p {
                            if let Some(n)=duration(&p.data){total+=n as u64;count+=1;}
                        }
                    }
                    if count==0 {continue}
                    if gp==u64::MAX||gp<total&&!eos{return Err(Error::Timestamp)}
                    start=Some(gp.saturating_sub(total));
                }
                if gp!=u64::MAX{end=gp;}
                if eos {break}
            }
            let pcm_start=start.unwrap_or(0);
            let n=end.checked_sub(pcm_start).and_then(|n|n.checked_sub(head.pre_skip as u64)).ok_or(Error::Timestamp)?;
            if n>i64::MAX as u64{return Err(Error::Timestamp)}
            samples=samples.checked_add(n as usize).ok_or(Error::Timestamp)?;
            links.push(Link{head,tags,serial,pcm_start,pcm_end:end,samples:n as usize,offset});
            if !sync.data.starts_with(b"OggS"){break}
        }
        Ok(Self{links,samples})
    }
}

impl OpusFile {
    /// Dimensiones tras Sound_resample de dwtools/Sound_extensions.cpp.
    pub fn sound_dimensions(&self)->(usize,usize,u32){
        let h=&self.links[0].head;
        let rate=if h.input_sample_rate==0 {44100}else{h.input_sample_rate};
        let n=(self.samples as f64*(1.0/48000.)*rate as f64).round() as usize;
        (h.channels,n,rate)
    }
}

pub mod entdec;

mod decoder;
impl OpusFile {
    pub fn read_float(&self,data:&[u8],mut callback:impl FnMut(usize,&[f32]))->Result<(),Error>{
        for (index,link) in self.links.iter().enumerate(){
            let h=&link.head;
            let mut decoder=decoder::Multistream::new(h);
            let mut sync=Sync::new(data.get(link.offset..).ok_or(Error::BadLink)?);
            let mut stream=Stream::new(link.serial);
            let mut skip=h.pre_skip;
            let mut left=link.samples;
            while left>0 {
                let Some(page)=next_page(&mut sync) else {break};
                if page.serial!=link.serial{continue}
                let eos=page.flags&4!=0;
                stream.pagein(page).ok_or(Error::BadLink)?;
                while let Some(result)=stream.packetout(){
                    let p=result.map_err(|_|Error::BadLink)?;
                    if duration(&p.data).is_none(){continue}
                    let pcm=decoder.decode(h,&p.data)?;
                    let count=pcm.len()/h.channels;
                    let start=skip.min(count);
                    skip-=start;
                    let take=left.min(count-start);
                    if take>0 {callback(index,&pcm[start*h.channels..(start+take)*h.channels]);}
                    left-=take;
                    if left==0 {break}
                }
                if eos{break}
            }
        }
        Ok(())
    }
}

mod tables;
mod indices;
mod nlsf;
mod resampler;
mod silk;

mod mdct;
mod celt;
mod rate;
mod pvq;
mod comb;
mod plc;
