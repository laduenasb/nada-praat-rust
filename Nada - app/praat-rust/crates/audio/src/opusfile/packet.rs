/* Copyright (c) 2011 Xiph.Org Foundation, Skype Limited
   Written by Jean-Marc Valin and Koen Vos */
/*
   Redistribution and use in source and binary forms, with or without
   modification, are permitted provided that the following conditions
   are met:

   - Redistributions of source code must retain the above copyright
   notice, this list of conditions and the following disclaimer.

   - Redistributions in binary form must reproduce the above copyright
   notice, this list of conditions and the following disclaimer in the
   documentation and/or other materials provided with the distribution.

   THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
   ``AS IS'' AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
   LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
   A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT OWNER
   OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL,
   EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO,
   PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR
   PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF
   LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING
   NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS
   SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
*/
// external/opusfile/opus/opus.c
/* Copyright (c) 2010 Xiph.Org Foundation, Skype Limited
   Written by Jean-Marc Valin and Koen Vos */
/*
   Redistribution and use in source and binary forms, with or without
   modification, are permitted provided that the following conditions
   are met:

   - Redistributions of source code must retain the above copyright
   notice, this list of conditions and the following disclaimer.

   - Redistributions in binary form must reproduce the above copyright
   notice, this list of conditions and the following disclaimer in the
   documentation and/or other materials provided with the distribution.

   THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
   ``AS IS'' AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
   LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
   A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT OWNER
   OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL,
   EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO,
   PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR
   PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF
   LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING
   NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS
   SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
*/
// external/opusfile/opus/opus_decoder.c

pub fn samples_per_frame(toc:u8,rate:usize)->usize{
    let shift=(toc>>3)&3;
    if toc&128!=0 {(rate<<shift)/400}
    else if toc&96==96 {if toc&8!=0 {rate/50}else{rate/100}}
    else if shift==3 {rate*60/1000}
    else {(rate<<shift)/100}
}

pub fn nb_frames(data:&[u8])->Option<usize>{
    Some(match *data.first()?&3 {
        0=>1,3=>(*data.get(1)?&63) as usize,_=>2,
    })
}

fn parse_size(data:&[u8],pos:&mut usize)->Option<usize> {
    let n=*data.get(*pos)? as usize;
    *pos+=1;
    if n<252 {return Some(n)}
    let extra=*data.get(*pos)? as usize;
    *pos+=1;
    Some(n+4*extra)
}

pub struct Packet<'a> {
    pub toc:u8,
    pub frames:Vec<&'a [u8]>,
    pub payload_offset:usize,
    pub packet_offset:usize,
}

pub fn parse(data:&[u8],delimited:bool)->Option<Packet<'_>> {
    let toc=*data.first()?;
    let count=nb_frames(data)?;
    if count==0||count*samples_per_frame(toc,48000)>5760{return None}
    let mut pos=1;
    let mut pad=0usize;
    let cbr=match toc&3 {
        0|2=>false,
        1=>true,
        _=>{
            let flags=data[1];
            pos+=1;
            if flags&64!=0 {
                loop {
                    let n=*data.get(pos)?;
                    pos+=1;
                    if n==255 {pad+=254}else{pad+=n as usize;break}
                }
            }
            flags&128==0
        }
    };
    let end=data.len().checked_sub(pad)?;
    let mut sizes=Vec::new();
    if !cbr {
        for _ in 1..count {sizes.push(parse_size(&data[..end],&mut pos)?);}
    }
    let last=if delimited {
        parse_size(&data[..end],&mut pos)?
    }else if cbr {
        let left=end.checked_sub(pos)?;
        if left%count!=0{return None}
        left/count
    }else{
        end.checked_sub(pos+sizes.iter().sum::<usize>())?
    };
    if last>1275{return None}
    sizes.resize(count,last);
    let payload_offset=pos;
    let mut frames=Vec::new();
    for size in sizes {
        frames.push(data[..end].get(pos..pos+size)?);
        pos+=size;
    }
    Some(Packet{toc,frames,payload_offset,packet_offset:pos+pad})
}
