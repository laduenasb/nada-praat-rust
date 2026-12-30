/********************************************************************
 *                                                                  *
 * THIS FILE IS PART OF THE libopusfile SOFTWARE CODEC SOURCE CODE. *
 * USE, DISTRIBUTION AND REPRODUCTION OF THIS LIBRARY SOURCE IS     *
 * GOVERNED BY A BSD-STYLE SOURCE LICENSE INCLUDED WITH THIS SOURCE *
 * IN 'COPYING'. PLEASE READ THESE TERMS BEFORE DISTRIBUTING.       *
 *                                                                  *
 * THE libopusfile SOURCE CODE IS (C) COPYRIGHT 2012-2020           *
 * by the Xiph.Org Foundation and contributors https://xiph.org/    *
 *                                                                  *
 ********************************************************************/
// external/opusfile/opusfile_info.cpp

use super::Error;

#[derive(Debug)]
pub struct Head {
    pub version:u8,
    pub channels:usize,
    pub pre_skip:usize,
    pub input_sample_rate:u32,
    pub output_gain:i16,
    pub family:u8,
    pub streams:usize,
    pub coupled:usize,
    pub mapping:Vec<u8>,
}
impl Head {
    pub fn parse(d:&[u8])->Result<Self,Error>{
        if !d.starts_with(b"OpusHead"){return Err(Error::NotFormat)}
        let version=*d.get(8).ok_or(Error::Header)?;
        if version>15{return Err(Error::Version)}
        if d.len()<19{return Err(Error::Header)}
        let channels=d[9] as usize;
        let pre_skip=u16::from_le_bytes([d[10],d[11]]) as usize;
        let input_sample_rate=u32::from_le_bytes(d[12..16].try_into().unwrap());
        let output_gain=i16::from_le_bytes([d[16],d[17]]);
        let family=d[18];
        let (streams,coupled,mapping)=match family {
            0=>{
                if !(1..=2).contains(&channels)||version<=1&&d.len()>19{return Err(Error::Header)}
                (1,channels-1,vec![0,1])
            }
            1=>{
                let size=21+channels;
                if !(1..=8).contains(&channels)||d.len()<size||version<=1&&d.len()>size{return Err(Error::Header)}
                let streams=d[19] as usize;
                let coupled=d[20] as usize;
                let map=&d[21..size];
                if streams==0||coupled>streams||map.iter().any(|&x|x!=255&&x as usize>=streams+coupled){
                    return Err(Error::Header)
                }
                (streams,coupled,map.to_vec())
            }
            255=>return Err(Error::Unimplemented),
            _=>return Err(Error::Header),
        };
        Ok(Self{version,channels,pre_skip,input_sample_rate,output_gain,family,streams,coupled,mapping})
    }
}

pub struct Tags {pub vendor:Vec<u8>,pub comments:Vec<Vec<u8>>,pub suffix:Vec<u8>}
impl Tags {
    pub fn parse(mut d:&[u8])->Result<Self,Error>{
        fn size(d:&mut &[u8])->Result<usize,Error>{
            let len=u32::from_le_bytes(d.get(..4).ok_or(Error::Header)?.try_into().unwrap());
            *d=&d[4..];
            Ok(len as usize)
        }
        fn field(d:&mut &[u8])->Result<Vec<u8>,Error>{
            let n=size(d)?;
            let x=d.get(..n).ok_or(Error::Header)?.to_vec();
            *d=&d[n..];
            Ok(x)
        }
        d=d.strip_prefix(b"OpusTags").ok_or(Error::NotFormat)?;
        let vendor=field(&mut d)?;
        let n=size(&mut d)?;
        if n>d.len()/4{return Err(Error::Header)}
        let mut comments=Vec::new();
        for _ in 0..n {comments.push(field(&mut d)?);}
        let suffix=if d.first().is_some_and(|x|x&1!=0){d.to_vec()}else{Vec::new()};
        Ok(Self{vendor,comments,suffix})
    }
}
